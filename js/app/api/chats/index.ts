import type { VercelRequest, VercelResponse } from '@vercel/node';
import { requireAuth } from '../_lib/auth.js';
import { createChat } from '../_lib/chat-store.js';
import {
  handleError,
  handleOptions,
  json,
  methodNotAllowed,
} from '../_lib/responses.js';

/** POST /api/chats — create a new chat. */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  if (req.method !== 'POST') {
    return methodNotAllowed(res, ['POST', 'OPTIONS']);
  }

  try {
    const user = await requireAuth(req);
    const body = (req.body ?? {}) as Record<string, unknown>;

    const chat = await createChat({
      userId: user.id,
      name: body.name ? String(body.name) : undefined,
      projectId: body.projectId ? String(body.projectId) : undefined,
      model: body.model ? String(body.model) : undefined,
    });

    return json(res, 200, { id: chat.id });
  } catch (error) {
    return handleError(res, error);
  }
}
