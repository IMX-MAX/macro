import type { VercelRequest, VercelResponse } from '@vercel/node';
import { AuthError } from './auth.js';

export function json(res: VercelResponse, status: number, body: unknown) {
  res.status(status).setHeader('Content-Type', 'application/json');
  res.json(body);
}

export function handleOptions(req: VercelRequest, res: VercelResponse) {
  if (req.method === 'OPTIONS') {
    res.status(204).end();
    return true;
  }
  return false;
}

export function handleError(res: VercelResponse, error: unknown) {
  if (error instanceof AuthError) {
    return json(res, error.status, { error: error.message });
  }
  console.error('[api]', error);
  return json(res, 500, {
    error: error instanceof Error ? error.message : 'Internal server error',
  });
}

export function methodNotAllowed(res: VercelResponse, allowed: string[]) {
  res.setHeader('Allow', allowed.join(', '));
  return json(res, 405, { error: 'Method not allowed' });
}
