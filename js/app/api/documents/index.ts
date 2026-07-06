import type { VercelRequest, VercelResponse } from '@vercel/node';
import { ID, Query } from 'node-appwrite';
import {
  APPWRITE_DATABASE_ID,
  COLLECTIONS,
  createAdminClient,
  ownerPermissions,
} from '../_lib/appwrite-server.js';
import { requireAuth } from '../_lib/auth.js';
import { toDocumentMetadata } from '../_lib/models.js';
import {
  handleError,
  handleOptions,
  json,
  methodNotAllowed,
} from '../_lib/responses.js';

/** GET /api/documents — list | POST /api/documents — create metadata row. */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  try {
    const user = await requireAuth(req);
    const { databases } = createAdminClient();

    if (req.method === 'GET') {
      const result = await databases.listDocuments(
        APPWRITE_DATABASE_ID,
        COLLECTIONS.documents,
        [
          Query.equal('ownerId', user.id),
          Query.isNull('deletedAt'),
          Query.orderDesc('$updatedAt'),
          Query.limit(100),
        ]
      );

      return json(res, 200, {
        documents: result.documents.map((doc) =>
          toDocumentMetadata(doc as Record<string, unknown>)
        ),
      });
    }

    if (req.method === 'POST') {
      const body = (req.body ?? {}) as Record<string, unknown>;
      const name = String(body.name ?? 'Untitled');
      const fileType = String(body.fileType ?? body.file_type ?? 'md');
      const projectId = body.projectId ? String(body.projectId) : undefined;

      const created = await databases.createDocument(
        APPWRITE_DATABASE_ID,
        COLLECTIONS.documents,
        ID.unique(),
        {
          name,
          ownerId: user.id,
          fileType,
          projectId,
          contentState: 'ready',
          contentLocation: 'appwrite_storage',
          uploaded: false,
        },
        ownerPermissions(user.id)
      );

      return json(res, 200, {
        document: toDocumentMetadata(created as Record<string, unknown>),
        presignedUrl: null,
        uploadRequired: false,
      });
    }

    return methodNotAllowed(res, ['GET', 'POST', 'OPTIONS']);
  } catch (error) {
    return handleError(res, error);
  }
}
