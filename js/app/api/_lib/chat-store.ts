import { ID, Query } from 'node-appwrite';
import {
  APPWRITE_DATABASE_ID,
  COLLECTIONS,
  createAdminClient,
  ownerPermissions,
} from './appwrite-server.js';

export type StoredChat = {
  id: string;
  userId: string;
  name: string;
  model?: string;
  projectId?: string;
  createdAt: string;
  updatedAt: string;
  deletedAt?: string;
};

export type StoredChatMessage = {
  id: string;
  chatId: string;
  role: 'user' | 'assistant' | 'system';
  content: string;
  attachments: unknown[];
  streamId?: string;
};

function mapChat(doc: Record<string, unknown>): StoredChat {
  return {
    id: String(doc.$id),
    userId: String(doc.userId),
    name: String(doc.name),
    model: doc.model ? String(doc.model) : undefined,
    projectId: doc.projectId ? String(doc.projectId) : undefined,
    createdAt: String(doc.$createdAt),
    updatedAt: String(doc.$updatedAt),
    deletedAt: doc.deletedAt ? String(doc.deletedAt) : undefined,
  };
}

function parseContent(raw: string): string | unknown[] {
  try {
    return JSON.parse(raw) as string | unknown[];
  } catch {
    return raw;
  }
}

function mapMessage(doc: Record<string, unknown>): StoredChatMessage {
  let attachments: unknown[] = [];
  if (doc.attachments) {
    try {
      attachments = JSON.parse(String(doc.attachments)) as unknown[];
    } catch {
      attachments = [];
    }
  }

  return {
    id: String(doc.$id),
    chatId: String(doc.chatId),
    role: String(doc.role) as StoredChatMessage['role'],
    content: String(doc.content),
    attachments,
    streamId: doc.streamId ? String(doc.streamId) : undefined,
  };
}

export async function createChat(args: {
  userId: string;
  name?: string;
  projectId?: string;
  model?: string;
}): Promise<StoredChat> {
  const { databases } = createAdminClient();
  const doc = await databases.createDocument(
    APPWRITE_DATABASE_ID,
    COLLECTIONS.chats,
    ID.unique(),
    {
      userId: args.userId,
      name: args.name ?? 'New Chat',
      projectId: args.projectId,
      model: args.model,
    },
    ownerPermissions(args.userId)
  );
  return mapChat(doc as Record<string, unknown>);
}

export async function getChat(chatId: string): Promise<StoredChat | null> {
  const { databases } = createAdminClient();
  try {
    const doc = await databases.getDocument(
      APPWRITE_DATABASE_ID,
      COLLECTIONS.chats,
      chatId
    );
    return mapChat(doc as Record<string, unknown>);
  } catch {
    return null;
  }
}

export async function listUserChats(userId: string): Promise<StoredChat[]> {
  const { databases } = createAdminClient();
  const result = await databases.listDocuments(
    APPWRITE_DATABASE_ID,
    COLLECTIONS.chats,
    [
      Query.equal('userId', userId),
      Query.isNull('deletedAt'),
      Query.orderDesc('$updatedAt'),
      Query.limit(100),
    ]
  );
  return result.documents.map((doc) =>
    mapChat(doc as Record<string, unknown>)
  );
}

export async function updateChat(
  chatId: string,
  patch: Record<string, unknown>
): Promise<StoredChat> {
  const { databases } = createAdminClient();
  const doc = await databases.updateDocument(
    APPWRITE_DATABASE_ID,
    COLLECTIONS.chats,
    chatId,
    patch
  );
  return mapChat(doc as Record<string, unknown>);
}

export async function softDeleteChat(chatId: string): Promise<void> {
  await updateChat(chatId, { deletedAt: new Date().toISOString() });
}

export async function listChatMessages(
  chatId: string
): Promise<StoredChatMessage[]> {
  const { databases } = createAdminClient();
  const result = await databases.listDocuments(
    APPWRITE_DATABASE_ID,
    COLLECTIONS.chatMessages,
    [
      Query.equal('chatId', chatId),
      Query.orderAsc('$createdAt'),
      Query.limit(500),
    ]
  );
  return result.documents.map((doc) =>
    mapMessage(doc as Record<string, unknown>)
  );
}

export async function addChatMessage(args: {
  chatId: string;
  role: StoredChatMessage['role'];
  content: string | unknown[];
  attachments?: unknown[];
  streamId?: string;
  messageId?: string;
}): Promise<StoredChatMessage> {
  const { databases } = createAdminClient();
  const chat = await getChat(args.chatId);
  if (!chat) {
    throw new Error('Chat not found');
  }

  const content =
    typeof args.content === 'string'
      ? args.content
      : JSON.stringify(args.content);

  const doc = await databases.createDocument(
    APPWRITE_DATABASE_ID,
    COLLECTIONS.chatMessages,
    args.messageId ?? ID.unique(),
    {
      chatId: args.chatId,
      role: args.role,
      content,
      attachments: args.attachments?.length
        ? JSON.stringify(args.attachments)
        : undefined,
      streamId: args.streamId,
    },
    ownerPermissions(chat.userId)
  );

  // Touch parent chat so soup/preview sort by latest activity.
  await databases.updateDocument(
    APPWRITE_DATABASE_ID,
    COLLECTIONS.chats,
    args.chatId,
    { name: chat.name }
  );

  return mapMessage(doc as Record<string, unknown>);
}

/** Convert stored messages to Mistral API format. */
export function toMistralMessages(
  messages: StoredChatMessage[],
  additionalInstructions?: string
): Array<{ role: 'system' | 'user' | 'assistant'; content: string }> {
  const result: Array<{ role: 'system' | 'user' | 'assistant'; content: string }> =
    [];

  if (additionalInstructions?.trim()) {
    result.push({ role: 'system', content: additionalInstructions.trim() });
  }

  for (const msg of messages) {
    const parsed = parseContent(msg.content);
    let text: string;
    if (typeof parsed === 'string') {
      text = parsed;
    } else if (Array.isArray(parsed)) {
      text = parsed
        .map((part) => {
          if (
            part &&
            typeof part === 'object' &&
            'type' in part &&
            part.type === 'text' &&
            'text' in part
          ) {
            return String(part.text);
          }
          return '';
        })
        .filter(Boolean)
        .join('\n');
    } else {
      text = String(parsed);
    }

    if (!text.trim()) continue;
    result.push({ role: msg.role, content: text });
  }

  return result;
}

/** Map stored chat + messages to the DCS GetChatResponse shape. */
export function toGetChatResponse(chat: StoredChat, messages: StoredChatMessage[]) {
  return {
    chat: {
      id: chat.id,
      name: chat.name,
      userId: chat.userId,
      model: chat.model,
      projectId: chat.projectId,
      createdAt: chat.createdAt,
      updatedAt: chat.updatedAt,
      messages: messages.map((msg) => ({
        id: msg.id,
        role: msg.role,
        attachments: msg.attachments,
        content: parseContent(msg.content),
      })),
    },
    userAccessLevel: 'owner' as const,
  };
}
