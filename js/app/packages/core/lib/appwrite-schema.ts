/**
 * Appwrite Databases schema for the Vercel serverless backend.
 *
 * Run `bun run setup-appwrite` once to create the database and collections
 * in your Appwrite project (requires APPWRITE_API_KEY with Databases scope).
 */

/** Appwrite Database ID — create with this exact ID via the setup script. */
export const APPWRITE_DATABASE_ID = 'macro';

/** Appwrite Storage bucket ID for document file blobs. */
export const APPWRITE_STORAGE_BUCKET_ID = 'macro-documents';

export const COLLECTIONS = {
  /** User profile extension (Appwrite Auth owns core identity). */
  profiles: 'profiles',
  /** Teams / workspaces. */
  teams: 'teams',
  /** Team membership rows. */
  teamMembers: 'team_members',
  /** Folder hierarchy. */
  projects: 'projects',
  /** Document metadata (+ optional inline markdown). */
  documents: 'documents',
  /** Chat channels (Phase 2 — schema ready, API stubbed). */
  channels: 'channels',
  /** Channel membership (Phase 2). */
  channelMembers: 'channel_members',
  /** Messages (Phase 2). */
  messages: 'messages',
  /** AI chat sessions. */
  chats: 'chats',
  /** Messages within an AI chat. */
  chatMessages: 'chat_messages',
} as const;

export type CollectionId = (typeof COLLECTIONS)[keyof typeof COLLECTIONS];

/** Collection attribute definitions consumed by the setup script. */
export const COLLECTION_SCHEMAS = {
  [COLLECTIONS.profiles]: {
    name: 'Profiles',
    attributes: [
      { key: 'userId', type: 'string', size: 64, required: true },
      { key: 'email', type: 'string', size: 320, required: true },
      { key: 'username', type: 'string', size: 128, required: false },
      { key: 'firstName', type: 'string', size: 128, required: false },
      { key: 'lastName', type: 'string', size: 128, required: false },
      { key: 'profilePicture', type: 'string', size: 2048, required: false },
      { key: 'teamId', type: 'string', size: 64, required: false },
      { key: 'tutorialComplete', type: 'boolean', required: false },
      { key: 'aiDataConsent', type: 'boolean', required: false },
    ],
    indexes: [
      { key: 'idx_userId', type: 'unique', attributes: ['userId'] },
      { key: 'idx_email', type: 'key', attributes: ['email'] },
    ],
  },
  [COLLECTIONS.teams]: {
    name: 'Teams',
    attributes: [
      { key: 'name', type: 'string', size: 256, required: true },
      { key: 'ownerId', type: 'string', size: 64, required: true },
      { key: 'slug', type: 'string', size: 128, required: false },
      { key: 'plan', type: 'string', size: 32, required: false },
    ],
    indexes: [{ key: 'idx_ownerId', type: 'key', attributes: ['ownerId'] }],
  },
  [COLLECTIONS.teamMembers]: {
    name: 'Team Members',
    attributes: [
      { key: 'teamId', type: 'string', size: 64, required: true },
      { key: 'userId', type: 'string', size: 64, required: true },
      { key: 'role', type: 'string', size: 32, required: true },
    ],
    indexes: [
      {
        key: 'idx_team_user',
        type: 'unique',
        attributes: ['teamId', 'userId'],
      },
    ],
  },
  [COLLECTIONS.projects]: {
    name: 'Projects',
    attributes: [
      { key: 'name', type: 'string', size: 512, required: true },
      { key: 'ownerId', type: 'string', size: 64, required: true },
      { key: 'parentId', type: 'string', size: 64, required: false },
      { key: 'deletedAt', type: 'string', size: 64, required: false },
    ],
    indexes: [{ key: 'idx_ownerId', type: 'key', attributes: ['ownerId'] }],
  },
  [COLLECTIONS.documents]: {
    name: 'Documents',
    attributes: [
      { key: 'name', type: 'string', size: 512, required: true },
      { key: 'ownerId', type: 'string', size: 64, required: true },
      { key: 'fileType', type: 'string', size: 32, required: true },
      { key: 'projectId', type: 'string', size: 64, required: false },
      { key: 'contentState', type: 'string', size: 32, required: false },
      { key: 'contentLocation', type: 'string', size: 32, required: false },
      { key: 'storageFileId', type: 'string', size: 64, required: false },
      { key: 'markdownContent', type: 'string', size: 500000, required: false },
      { key: 'deletedAt', type: 'string', size: 64, required: false },
      { key: 'uploaded', type: 'boolean', required: false },
    ],
    indexes: [
      { key: 'idx_ownerId', type: 'key', attributes: ['ownerId'] },
      { key: 'idx_projectId', type: 'key', attributes: ['projectId'] },
    ],
  },
  [COLLECTIONS.channels]: {
    name: 'Channels',
    attributes: [
      { key: 'name', type: 'string', size: 256, required: false },
      { key: 'channelType', type: 'string', size: 32, required: true },
      { key: 'ownerId', type: 'string', size: 64, required: true },
      { key: 'teamId', type: 'string', size: 64, required: false },
      { key: 'deletedAt', type: 'string', size: 64, required: false },
    ],
    indexes: [{ key: 'idx_ownerId', type: 'key', attributes: ['ownerId'] }],
  },
  [COLLECTIONS.channelMembers]: {
    name: 'Channel Members',
    attributes: [
      { key: 'channelId', type: 'string', size: 64, required: true },
      { key: 'userId', type: 'string', size: 64, required: true },
      { key: 'role', type: 'string', size: 32, required: true },
    ],
    indexes: [
      {
        key: 'idx_channel_user',
        type: 'unique',
        attributes: ['channelId', 'userId'],
      },
    ],
  },
  [COLLECTIONS.messages]: {
    name: 'Messages',
    attributes: [
      { key: 'channelId', type: 'string', size: 64, required: true },
      { key: 'senderId', type: 'string', size: 64, required: true },
      { key: 'content', type: 'string', size: 100000, required: true },
      { key: 'threadId', type: 'string', size: 64, required: false },
      { key: 'deletedAt', type: 'string', size: 64, required: false },
    ],
    indexes: [{ key: 'idx_channelId', type: 'key', attributes: ['channelId'] }],
  },
  [COLLECTIONS.chats]: {
    name: 'Chats',
    attributes: [
      { key: 'userId', type: 'string', size: 64, required: true },
      { key: 'name', type: 'string', size: 512, required: true },
      { key: 'model', type: 'string', size: 128, required: false },
      { key: 'projectId', type: 'string', size: 64, required: false },
      { key: 'deletedAt', type: 'string', size: 64, required: false },
    ],
    indexes: [{ key: 'idx_userId', type: 'key', attributes: ['userId'] }],
  },
  [COLLECTIONS.chatMessages]: {
    name: 'Chat Messages',
    attributes: [
      { key: 'chatId', type: 'string', size: 64, required: true },
      { key: 'role', type: 'string', size: 16, required: true },
      { key: 'content', type: 'string', size: 500000, required: true },
      { key: 'attachments', type: 'string', size: 10000, required: false },
      { key: 'streamId', type: 'string', size: 64, required: false },
    ],
    indexes: [{ key: 'idx_chatId', type: 'key', attributes: ['chatId'] }],
  },
} as const;
