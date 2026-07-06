import {
  Account,
  Client,
  Databases,
  ID,
  Permission,
  Query,
  Role,
  Storage,
  Users,
} from 'node-appwrite';

export const APPWRITE_DATABASE_ID = process.env.APPWRITE_DATABASE_ID || 'macro';
export const APPWRITE_STORAGE_BUCKET_ID =
  process.env.APPWRITE_STORAGE_BUCKET_ID || 'macro-documents';

export const COLLECTIONS = {
  profiles: 'profiles',
  teams: 'teams',
  teamMembers: 'team_members',
  projects: 'projects',
  documents: 'documents',
  channels: 'channels',
  channelMembers: 'channel_members',
  messages: 'messages',
  chats: 'chats',
  chatMessages: 'chat_messages',
} as const;

function requireEnv(name: string): string {
  const value = process.env[name];
  if (!value) {
    throw new Error(`Missing required environment variable: ${name}`);
  }
  return value;
}

/** Server-side Appwrite admin client (API key auth). */
export function createAdminClient() {
  const client = new Client()
    .setEndpoint(requireEnv('APPWRITE_ENDPOINT'))
    .setProject(requireEnv('APPWRITE_PROJECT_ID'))
    .setKey(requireEnv('APPWRITE_API_KEY'));

  return {
    client,
    databases: new Databases(client),
    storage: new Storage(client),
    users: new Users(client),
  };
}

/** Appwrite client scoped to the caller's JWT. */
export function createUserClient(jwt: string) {
  const client = new Client()
    .setEndpoint(requireEnv('APPWRITE_ENDPOINT'))
    .setProject(requireEnv('APPWRITE_PROJECT_ID'))
    .setJWT(jwt);

  return {
    client,
    account: new Account(client),
    databases: new Databases(client),
    storage: new Storage(client),
  };
}

export {
  APPWRITE_DATABASE_ID,
  APPWRITE_STORAGE_BUCKET_ID,
  COLLECTIONS,
  ID,
  Permission,
  Query,
  Role,
};

/** Document-level permissions for a single owner. */
export function ownerPermissions(userId: string) {
  return [
    Permission.read(Role.user(userId)),
    Permission.update(Role.user(userId)),
    Permission.delete(Role.user(userId)),
  ];
}

/** Default permissions for a newly created user profile. */
export function profilePermissions(userId: string) {
  return ownerPermissions(userId);
}
