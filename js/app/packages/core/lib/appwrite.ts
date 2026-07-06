import { Account, Client, Databases } from 'appwrite';

const APPWRITE_ENDPOINT =
  import.meta.env.VITE_APPWRITE_ENDPOINT || 'https://tor.cloud.appwrite.io/v1';
const APPWRITE_PROJECT_ID =
  import.meta.env.VITE_APPWRITE_PROJECT_ID || '69bdb28e003c4db80f0a';

const client = new Client()
  .setEndpoint(APPWRITE_ENDPOINT)
  .setProject(APPWRITE_PROJECT_ID);

const account = new Account(client);
const databases = new Databases(client);

/** Create a short-lived JWT for Vercel API routes (Authorization: Bearer). */
export async function createAppwriteJwt(): Promise<string | null> {
  try {
    const session = await account.getSession('current');
    if (!session) return null;
    const token = await account.createJWT();
    return token.jwt;
  } catch {
    return null;
  }
}

export { account, client, databases };
