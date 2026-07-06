import type { VercelRequest, VercelResponse } from '@vercel/node';
import { requireAuth } from '../_lib/auth.js';
import {
  handleError,
  handleOptions,
  json,
  methodNotAllowed,
} from '../_lib/responses.js';

/** GET /api/comms/channels — stub (channels ship in Phase 2). */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  if (req.method !== 'GET') {
    return methodNotAllowed(res, ['GET', 'OPTIONS']);
  }

  try {
    await requireAuth(req);
    return json(res, 200, { channels: [] });
  } catch (error) {
    return handleError(res, error);
  }
}
