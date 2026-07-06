import type { VercelRequest, VercelResponse } from '@vercel/node';
import { requireAuth } from '../../_lib/auth.js';
import {
  handleError,
  handleOptions,
  json,
  methodNotAllowed,
} from '../../_lib/responses.js';

/** GET /api/attachments/:attachment_id/chats — stub for Vercel MVP. */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  if (req.method !== 'GET') {
    return methodNotAllowed(res, ['GET', 'OPTIONS']);
  }

  try {
    await requireAuth(req);
    return json(res, 200, { chats: [] });
  } catch (error) {
    return handleError(res, error);
  }
}
