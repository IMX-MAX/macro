import type { VercelRequest, VercelResponse } from '@vercel/node';
import {
  handleOptions,
  json,
  methodNotAllowed,
} from '../../_lib/responses.js';

/** POST /api/stream/chat/message/stop — no-op stub for Vercel MVP. */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  if (req.method !== 'POST') {
    return methodNotAllowed(res, ['POST', 'OPTIONS']);
  }

  return json(res, 200, { success: true });
}
