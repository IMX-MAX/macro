import type { VercelRequest, VercelResponse } from '@vercel/node';
import { ID, Query } from 'node-appwrite';
import {
  APPWRITE_DATABASE_ID,
  COLLECTIONS,
  createAdminClient,
  ownerPermissions,
} from '../_lib/appwrite-server.js';
import { requireAuth } from '../_lib/auth.js';
import { toProject } from '../_lib/models.js';
import {
  handleError,
  handleOptions,
  json,
  methodNotAllowed,
} from '../_lib/responses.js';

/** GET /api/projects — list | POST /api/projects — create folder. */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  try {
    const user = await requireAuth(req);
    const { databases } = createAdminClient();

    if (req.method === 'GET') {
      const result = await databases.listDocuments(
        APPWRITE_DATABASE_ID,
        COLLECTIONS.projects,
        [
          Query.equal('ownerId', user.id),
          Query.isNull('deletedAt'),
          Query.orderDesc('$updatedAt'),
        ]
      );

      return json(res, 200, {
        projects: result.documents.map((doc) =>
          toProject(doc as Record<string, unknown>)
        ),
      });
    }

    if (req.method === 'POST') {
      const body = (req.body ?? {}) as Record<string, unknown>;
      const name = String(body.name ?? 'Untitled folder');
      const parentId = body.parentId ? String(body.parentId) : undefined;

      const created = await databases.createDocument(
        APPWRITE_DATABASE_ID,
        COLLECTIONS.projects,
        ID.unique(),
        {
          name,
          ownerId: user.id,
          parentId,
        },
        ownerPermissions(user.id)
      );

      return json(res, 200, toProject(created as Record<string, unknown>));
    }

    return methodNotAllowed(res, ['GET', 'POST', 'OPTIONS']);
  } catch (error) {
    return handleError(res, error);
  }
}
