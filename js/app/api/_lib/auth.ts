import type { VercelRequest } from '@vercel/node';
import { Account } from 'node-appwrite';
import { createAdminClient, createUserClient } from './appwrite-server.js';

export type AuthUser = {
  id: string;
  email: string;
  name: string;
};

function extractBearerToken(req: VercelRequest): string | null {
  const header = req.headers.authorization;
  if (!header?.startsWith('Bearer ')) {
    return null;
  }
  return header.slice('Bearer '.length).trim();
}

/** Validates the Appwrite JWT and returns the authenticated user. */
export async function requireAuth(req: VercelRequest): Promise<AuthUser> {
  const jwt = extractBearerToken(req);
  if (!jwt) {
    throw new AuthError('Missing Authorization bearer token', 401);
  }

  const { client } = createUserClient(jwt);
  const account = new Account(client);

  try {
    const user = await account.get();
    return {
      id: user.$id,
      email: user.email,
      name: user.name || user.email,
    };
  } catch {
    throw new AuthError('Invalid or expired session', 401);
  }
}

/** Optional auth — returns null when unauthenticated. */
export async function optionalAuth(
  req: VercelRequest
): Promise<AuthUser | null> {
  try {
    return await requireAuth(req);
  } catch (error) {
    if (error instanceof AuthError && error.status === 401) {
      return null;
    }
    throw error;
  }
}

export class AuthError extends Error {
  constructor(
    message: string,
    readonly status: number
  ) {
    super(message);
    this.name = 'AuthError';
  }
}

/** Fetch user record via admin API (for profile bootstrap). */
export async function getAdminUser(userId: string) {
  const { users } = createAdminClient();
  return users.get(userId);
}
