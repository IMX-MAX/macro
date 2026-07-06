import { ID, Query } from 'node-appwrite';
import {
  APPWRITE_DATABASE_ID,
  COLLECTIONS,
  createAdminClient,
  profilePermissions,
} from './appwrite-server.js';
import type { AuthUser } from './auth.js';

type ProfileDoc = {
  userId: string;
  email: string;
  username?: string;
  firstName?: string;
  lastName?: string;
  profilePicture?: string;
  teamId?: string;
  tutorialComplete?: boolean;
  aiDataConsent?: boolean;
};

/** Load or create the user's profile document in Appwrite Databases. */
export async function ensureProfile(user: AuthUser): Promise<ProfileDoc> {
  const { databases } = createAdminClient();

  const existing = await databases.listDocuments(
    APPWRITE_DATABASE_ID,
    COLLECTIONS.profiles,
    [Query.equal('userId', user.id), Query.limit(1)]
  );

  if (existing.documents.length > 0) {
    return existing.documents[0] as unknown as ProfileDoc;
  }

  const created = await databases.createDocument(
    APPWRITE_DATABASE_ID,
    COLLECTIONS.profiles,
    ID.unique(),
    {
      userId: user.id,
      email: user.email,
      username: user.email.split('@')[0],
      tutorialComplete: false,
      aiDataConsent: false,
    },
    profilePermissions(user.id)
  );

  return created as unknown as ProfileDoc;
}

export function displayName(profile: ProfileDoc, fallback: string): string {
  const parts = [profile.firstName, profile.lastName].filter(Boolean);
  if (parts.length > 0) {
    return parts.join(' ');
  }
  return profile.username || fallback;
}

/** Map an Appwrite document row to the frontend DocumentMetadata shape. */
export function toDocumentMetadata(doc: Record<string, unknown>) {
  return {
    id: doc.$id,
    name: doc.name,
    owner: doc.ownerId,
    fileType: doc.fileType,
    projectId: doc.projectId ?? null,
    createdAt: doc.$createdAt,
    updatedAt: doc.$updatedAt,
    uploaded: doc.uploaded ?? true,
    contentState: doc.contentState ?? 'ready',
    contentLocation: doc.contentLocation ?? 'appwrite_storage',
  };
}

/** Map an Appwrite project row to the frontend Project shape. */
export function toProject(doc: Record<string, unknown>) {
  return {
    id: doc.$id,
    name: doc.name,
    userId: doc.ownerId,
    parentId: doc.parentId ?? null,
    createdAt: doc.$createdAt,
    updatedAt: doc.$updatedAt,
  };
}
