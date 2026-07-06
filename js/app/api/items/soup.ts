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
 * POST /api/items/soup — simplified home feed (documents only for now).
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

    const result = await databases.listDocuments(
      APPWRITE_DATABASE_ID,
      COLLECTIONS.documents,
      [
        Query.equal('ownerId', user.id),
        Query.isNull('deletedAt'),
        Query.orderDesc('$updatedAt'),
        Query.limit(50),
      ]
    );

    const items = result.documents.map((doc) => ({
      id: doc.$id,
      name: doc.name,
      entityType: 'Document',
      fileType: doc.fileType,
      updatedAt: doc.$updatedAt,
      owner: doc.ownerId,
    }));

    return json(res, 200, {
      items,
      nextCursor: null,
      hasMore: false,
    });
  } catch (error) {
    return handleError(res, error);
  }
}
