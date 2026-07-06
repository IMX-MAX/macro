import type { VercelRequest, VercelResponse } from '@vercel/node';
import { requireAuth } from '../_lib/auth.js';
import { displayName, ensureProfile } from '../_lib/models.js';
import {
  handleError,
  handleOptions,
  json,
  methodNotAllowed,
} from '../_lib/responses.js';

/**
 * GET /api/user/legacy_user_permissions
 *
 * Compatibility shim for the SolidJS app's auth bootstrap query.
 */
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
      permissions: ['user'],
      licenseStatus: 'active',
      tutorialComplete: profile.tutorialComplete ?? false,
      group: null,
      hasChromeExt: false,
      hasTrialed: false,
      aiDataConsent: profile.aiDataConsent ?? false,
      referralCode: '',
    });
  } catch (error) {
    return handleError(res, error);
  }
}
