import type { VercelRequest, VercelResponse } from '@vercel/node';
import { requireAuth } from '../../_lib/auth.js';
import { getChat } from '../../_lib/chat-store.js';
import {
  handleError,
  handleOptions,
  json,
  methodNotAllowed,
} from '../../_lib/responses.js';

/** GET /api/chats/:id/permissions — owner-only sharing stub. */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  const id = req.query.id as string | undefined;
  if (!id) {
    return json(res, 400, { error: 'Missing chat id' });
  }

  if (req.method !== 'GET') {
    return methodNotAllowed(res, ['GET', 'OPTIONS']);
  }

  try {
    const user = await requireAuth(req);
    const chat = await getChat(id);

    if (!chat || chat.deletedAt) {
      return json(res, 404, { error: 'Chat not found' });
    }

    if (chat.userId !== user.id) {
      return json(res, 403, { error: 'Forbidden' });
    }

    return json(res, 200, {
      permissions: {
        id: chat.id,
        owner: chat.userId,
        isPublic: false,
      },
    });
  } catch (error) {
    return handleError(res, error);
  }
}
