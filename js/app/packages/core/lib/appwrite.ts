import { Account, Client, Databases } from 'appwrite';

// Vela project (Appwrite Cloud, Toronto region).
const APPWRITE_ENDPOINT = 'https://tor.cloud.appwrite.io/v1';
const APPWRITE_PROJECT_ID = '69bdb28e003c4db80f0a';

const client = new Client()
  .setEndpoint(APPWRITE_ENDPOINT)
  .setProject(APPWRITE_PROJECT_ID);

const account = new Account(client);
const databases = new Databases(client);

export { account, client, databases };
