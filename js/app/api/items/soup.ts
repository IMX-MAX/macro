import type { VercelRequest, VercelResponse } from '@vercel/node';
import { Query } from 'node-appwrite';
import {
  APPWRITE_DATABASE_ID,
  COLLECTIONS,
  createAdminClient,
} from '../_lib/appwrite-server.js';
import { requireAuth } from '../_lib/auth.js';
import {
  handleError,
  handleOptions,
  json,
  methodNotAllowed,
} from '../_lib/responses.js';

/**
 * POST /api/items/soup — simplified home feed (documents + chats).
 * Returns an empty page shape the frontend can render without channels/email.
 */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  if (req.method !== 'POST' && req.method !== 'GET') {
    return methodNotAllowed(res, ['GET', 'POST', 'OPTIONS']);
  }

  try {
    const user = await requireAuth(req);
    const { databases } = createAdminClient();

    const [documentsResult, chatsResult] = await Promise.all([
      databases.listDocuments(APPWRITE_DATABASE_ID, COLLECTIONS.documents, [
        Query.equal('ownerId', user.id),
        Query.isNull('deletedAt'),
        Query.orderDesc('$updatedAt'),
        Query.limit(50),
      ]),
      databases.listDocuments(APPWRITE_DATABASE_ID, COLLECTIONS.chats, [
        Query.equal('userId', user.id),
        Query.isNull('deletedAt'),
        Query.orderDesc('$updatedAt'),
        Query.limit(50),
      ]),
    ]);

    const documentItems = documentsResult.documents.map((doc) => ({
      id: doc.$id,
      name: doc.name,
      entityType: 'Document',
      fileType: doc.fileType,
      updatedAt: doc.$updatedAt,
      owner: doc.ownerId,
    }));

    const chatItems = chatsResult.documents.map((chat) => ({
      id: chat.$id,
      name: chat.name,
      entityType: 'Chat',
      fileType: 'chat',
      updatedAt: chat.$updatedAt,
      owner: chat.userId,
    }));

    const items = [...documentItems, ...chatItems].sort(
      (a, b) =>
        new Date(String(b.updatedAt)).getTime() -
        new Date(String(a.updatedAt)).getTime()
    );

    return json(res, 200, {
      items,
      nextCursor: null,
      hasMore: false,
    });
  } catch (error) {
    return handleError(res, error);
  }
}
