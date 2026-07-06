import type { VercelRequest, VercelResponse } from '@vercel/node';
import {
  APPWRITE_DATABASE_ID,
  COLLECTIONS,
  createAdminClient,
} from '../_lib/appwrite-server.js';
import { requireAuth } from '../_lib/auth.js';
import { toDocumentMetadata } from '../_lib/models.js';
import {
  handleError,
  handleOptions,
  json,
  methodNotAllowed,
} from '../_lib/responses.js';

/** GET/PATCH/DELETE /api/documents/:id */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  const id = req.query.id as string | undefined;
  if (!id) {
    return json(res, 400, { error: 'Missing document id' });
  }

  try {
    const user = await requireAuth(req);
    const { databases } = createAdminClient();

    const existing = await databases.getDocument(
      APPWRITE_DATABASE_ID,
      COLLECTIONS.documents,
      id
    );

    if (existing.ownerId !== user.id) {
      return json(res, 403, { error: 'Forbidden' });
    }

    if (req.method === 'GET') {
      return json(res, 200, {
        ...toDocumentMetadata(existing as Record<string, unknown>),
        markdownContent: existing.markdownContent ?? null,
      });
    }

    if (req.method === 'PATCH') {
      const body = (req.body ?? {}) as Record<string, unknown>;
      const patch: Record<string, unknown> = {};
      if (body.name !== undefined) patch.name = String(body.name);
      if (body.markdownContent !== undefined) {
        patch.markdownContent = String(body.markdownContent);
        patch.uploaded = true;
        patch.contentState = 'ready';
      }

      const updated = await databases.updateDocument(
        APPWRITE_DATABASE_ID,
        COLLECTIONS.documents,
        id,
        patch
      );

      return json(
        res,
        200,
        toDocumentMetadata(updated as Record<string, unknown>)
      );
    }

    if (req.method === 'DELETE') {
      await databases.updateDocument(
        APPWRITE_DATABASE_ID,
        COLLECTIONS.documents,
        id,
        { deletedAt: new Date().toISOString() }
      );
      return json(res, 200, { success: true });
    }

    return methodNotAllowed(res, ['GET', 'PATCH', 'DELETE', 'OPTIONS']);
  } catch (error) {
    return handleError(res, error);
  }
}
