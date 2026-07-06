import type { VercelRequest, VercelResponse } from '@vercel/node';
import { ID } from 'node-appwrite';
import { requireAuth } from '../_lib/auth.js';
import {
  addChatMessage,
  createChat,
  getChat,
  listChatMessages,
  toMistralMessages,
  updateChat,
} from '../_lib/chat-store.js';
import { mistralChatCompletion } from '../_lib/mistral.js';
import {
  handleError,
  handleOptions,
  json,
  methodNotAllowed,
} from '../_lib/responses.js';

const DEFAULT_MODEL = 'mistral/mistral-small-latest';

function writeSse(
  res: VercelResponse,
  event: string,
  data: unknown
): void {
  res.write(`event: ${event}\ndata: ${JSON.stringify(data)}\n\n`);
}

/** POST /api/stream/chat/message — stream an AI response via SSE. */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  if (req.method !== 'POST') {
    return methodNotAllowed(res, ['POST', 'OPTIONS']);
  }

  try {
    const user = await requireAuth(req);
    const body = (req.body ?? {}) as Record<string, unknown>;
    const content = String(body.content ?? '').trim();
    if (!content) {
      return json(res, 400, { error: 'Message content is required' });
    }

    const model = String(body.model ?? DEFAULT_MODEL);
    const additionalInstructions = body.additional_instructions
      ? String(body.additional_instructions)
      : undefined;

    let chatId = body.chat_id ? String(body.chat_id) : undefined;
    let chat = chatId ? await getChat(chatId) : null;

    if (chat && (chat.deletedAt || chat.userId !== user.id)) {
      return json(res, 403, { error: 'Forbidden' });
    }

    if (!chat) {
      chat = await createChat({ userId: user.id, model });
      chatId = chat.id;
    } else if (!chat.model) {
      await updateChat(chat.id, { model });
    }

    const userMessageId = ID.unique();
    await addChatMessage({
      chatId: chatId!,
      role: 'user',
      content,
      attachments: Array.isArray(body.attachments) ? body.attachments : [],
      messageId: userMessageId,
    });

    const assistantMessageId = ID.unique();
    const streamId = assistantMessageId;

    res.setHeader('Content-Type', 'text/event-stream; charset=utf-8');
    res.setHeader('Cache-Control', 'no-cache, no-transform');
    res.setHeader('Connection', 'keep-alive');
    res.setHeader('X-Accel-Buffering', 'no');

    writeSse(res, 'meta', {
      chat_id: chatId,
      message_id: assistantMessageId,
      stream_id: streamId,
    });

    const history = await listChatMessages(chatId!);
    const mistralMessages = toMistralMessages(history, additionalInstructions);

    const mistralResponse = await mistralChatCompletion({
      model,
      messages: mistralMessages,
      stream: true,
    });

    const reader = mistralResponse.body?.getReader();
    if (!reader) {
      writeSse(res, 'error', { message: 'No response stream from Mistral' });
      res.end();
      return;
    }

    const decoder = new TextDecoder();
    let buffer = '';
    let fullText = '';

    while (true) {
      const { done, value } = await reader.read();
      if (done) break;

      buffer += decoder.decode(value, { stream: true });
      const lines = buffer.split('\n');
      buffer = lines.pop() ?? '';

      for (const line of lines) {
        const trimmed = line.trim();
        if (!trimmed.startsWith('data:')) continue;
        const payload = trimmed.slice(5).trim();
        if (payload === '[DONE]') continue;

        try {
          const parsed = JSON.parse(payload) as {
            choices?: Array<{ delta?: { content?: string } }>;
          };
          const delta = parsed.choices?.[0]?.delta?.content;
          if (!delta) continue;

          fullText += delta;
          writeSse(res, 'chunk', {
            type: 'chat_message_response',
            chat_id: chatId,
            message_id: assistantMessageId,
            stream_id: streamId,
            content: { type: 'text', text: delta },
          });
        } catch {
          // skip malformed SSE lines
        }
      }
    }

    writeSse(res, 'chunk', {
      type: 'stream_end',
      stream_id: streamId,
    });

    await addChatMessage({
      chatId: chatId!,
      role: 'assistant',
      content: [{ type: 'text', text: fullText }],
      streamId,
      messageId: assistantMessageId,
    });

    res.end();
  } catch (error) {
    if (!res.headersSent) {
      return handleError(res, error);
    }
    writeSse(res, 'error', {
      message: error instanceof Error ? error.message : 'Stream failed',
    });
    res.end();
  }
}
