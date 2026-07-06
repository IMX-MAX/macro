import type { VercelRequest, VercelResponse } from '@vercel/node';
import { requireAuth } from '../_lib/auth.js';
import { displayName, ensureProfile } from '../_lib/models.js';
import {
  handleError,
  handleOptions,
  json,
  methodNotAllowed,
} from '../_lib/responses.js';

/** GET /api/user/me — current user profile. */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  if (req.method !== 'GET') {
    return methodNotAllowed(res, ['GET', 'OPTIONS']);
  }

  try {
    const user = await requireAuth(req);
    const profile = await ensureProfile(user);

    return json(res, 200, {
      userId: user.id,
      email: user.email,
      name: displayName(profile, user.name),
      organizationId: profile.teamId ?? null,
    });
  } catch (error) {
    return handleError(res, error);
  }
}
