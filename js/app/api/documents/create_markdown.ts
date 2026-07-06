import type { VercelRequest, VercelResponse } from '@vercel/node';
import { ID } from 'node-appwrite';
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

/** POST /api/documents/create_markdown — create a markdown document with inline content. */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  if (req.method !== 'POST') {
    return methodNotAllowed(res, ['POST', 'OPTIONS']);
  }

  try {
    const user = await requireAuth(req);
    const body = (req.body ?? {}) as Record<string, unknown>;
    const name = String(body.name ?? 'Untitled');
    const content = String(body.content ?? body.markdown ?? '');
    const projectId = body.projectId ? String(body.projectId) : undefined;

    const { databases } = createAdminClient();

    const created = await databases.createDocument(
      APPWRITE_DATABASE_ID,
      COLLECTIONS.documents,
      ID.unique(),
      {
        name,
        ownerId: user.id,
        fileType: 'md',
        projectId,
        markdownContent: content,
        contentState: 'ready',
        contentLocation: 'inline',
        uploaded: true,
      },
      ownerPermissions(user.id)
    );

    return json(res, 200, {
      document: toDocumentMetadata(created as Record<string, unknown>),
    });
  } catch (error) {
    return handleError(res, error);
  }
}
