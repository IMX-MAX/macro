import { Client, Account, ID, OAuthProvider } from 'appwrite';
import { SERVER_HOSTS } from '@core/constant/servers';
import { makePersisted } from '@solid-primitives/storage';
import { createSignal } from 'solid-js';
import { logger } from '@observability';

const appwriteHost = SERVER_HOSTS['appwrite'] || 'http://localhost:80/v1';
const appwriteProjectId =
  import.meta.env.VITE_APPWRITE_PROJECT_ID || 'macro-local';

const client = new Client();
client.setEndpoint(appwriteHost).setProject(appwriteProjectId);

const account = new Account(client);

type Token = {
  accessToken: string;
  refreshToken: string;
  expiresAt: number;
};

const [accessTokenData, setAccessTokenData] = makePersisted(
  createSignal<Token | null>(null),
  { name: 'macroAccessToken' },
);

function getExpiresAt(token: string) {
  try {
    const payload = JSON.parse(atob(token.split('.')[1]));
    return payload.exp;
  } catch {
    return 0;
  }
}

let ongoingRefresh: Promise<string | null> | null = null;

async function getAccessToken(): Promise<string | null> {
  const data = accessTokenData();
  if (!data) {
    return null;
  }

  const { accessToken, refreshToken, expiresAt } = data;
  if (expiresAt < Date.now() / 1000) {
    if (ongoingRefresh) {
      return await ongoingRefresh;
    }

    ongoingRefresh = (async () => {
      try {
        const session = await account.getSession('current');
        if (session) {
          const token = await account.createToken(session.$id);
          setAccessTokenData({
            accessToken: token.jwt,
            refreshToken: session.$id,
            expiresAt: getExpiresAt(token.jwt),
          });
          return token.jwt;
        }
        return null;
      } catch (error) {
        logger.error('Error refreshing Appwrite token', { error });
        return null;
      } finally {
        ongoingRefresh = null;
      }
    })();

    return await ongoingRefresh;
  }

  return accessToken;
}

export const appwriteAuth = {
  /** Get the Appwrite client instance */
  getClient() {
    return client;
  },

  /** Get the Appwrite account instance */
  getAccount() {
    return account;
  },

  /** Initiate Google OAuth login via Appwrite */
  loginWithGoogle(successUrl?: string, failureUrl?: string) {
    const baseSuccess = successUrl || window.location.origin + '/oauth/redirect';
    const baseFailure = failureUrl || window.location.origin + '/';

    account.createOAuth2Session(
      OAuthProvider.Google,
      baseSuccess,
      baseFailure,
    );
  },

  /** Get the stored access token */
  getAccessToken,

  /** Check if user is authenticated */
  async isAuthenticated() {
    try {
      const session = await account.get();
      return !!session.$id;
    } catch {
      return false;
    }
  },

  /** Logout from Appwrite */
  async logout() {
    try {
      await account.deleteSession('current');
    } catch {
      // Session may already be deleted
    }
    setAccessTokenData(null);
  },

  /** Set tokens after OAuth callback */
  setTokens(accessToken: string, sessionId: string) {
    setAccessTokenData({
      accessToken,
      refreshToken: sessionId,
      expiresAt: getExpiresAt(accessToken),
    });
  },
};

export { client, account };
export default appwriteAuth;
