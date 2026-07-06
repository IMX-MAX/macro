#!/usr/bin/env bun
/**
 * Creates the Macro Appwrite database, collections, attributes, indexes,
 * and storage bucket. Run once against your Appwrite project:
 *
 *   APPWRITE_ENDPOINT=https://tor.cloud.appwrite.io/v1 \
 *   APPWRITE_PROJECT_ID=69bdb28e003c4db80f0a \
 *   APPWRITE_API_KEY=your_server_key \
 *   bun run setup-appwrite
 */
import {
  Client,
  Databases,
  ID,
  IndexType,
  Permission,
  Role,
  Storage,
} from 'node-appwrite';
import {
  APPWRITE_DATABASE_ID,
  APPWRITE_STORAGE_BUCKET_ID,
  COLLECTION_SCHEMAS,
  COLLECTIONS,
} from '../packages/core/lib/appwrite-schema.ts';

function requireEnv(name: string): string {
  const value = process.env[name];
  if (!value) throw new Error(`Missing ${name}`);
  return value;
}

const endpoint = requireEnv('APPWRITE_ENDPOINT');
const projectId = requireEnv('APPWRITE_PROJECT_ID');
const apiKey = requireEnv('APPWRITE_API_KEY');

const client = new Client().setEndpoint(endpoint).setProject(projectId).setKey(apiKey);
const databases = new Databases(client);
const storage = new Storage(client);

async function sleep(ms: number) {
  await new Promise((r) => setTimeout(r, ms));
}

async function ensureDatabase() {
  try {
    await databases.get(APPWRITE_DATABASE_ID);
    console.log(`✓ database "${APPWRITE_DATABASE_ID}" exists`);
  } catch {
    await databases.create(APPWRITE_DATABASE_ID, 'Macro');
    console.log(`+ created database "${APPWRITE_DATABASE_ID}"`);
  }
}

async function ensureStorageBucket() {
  try {
    await storage.getBucket(APPWRITE_STORAGE_BUCKET_ID);
    console.log(`✓ bucket "${APPWRITE_STORAGE_BUCKET_ID}" exists`);
  } catch {
    await storage.createBucket(
      APPWRITE_STORAGE_BUCKET_ID,
      'Macro Documents',
      [
        Permission.read(Role.any()),
        Permission.create(Role.users()),
        Permission.update(Role.users()),
        Permission.delete(Role.users()),
      ],
      true,
      undefined,
      undefined,
      ['*'],
      undefined,
      true,
      500000000
    );
    console.log(`+ created bucket "${APPWRITE_STORAGE_BUCKET_ID}"`);
  }
}

type StringAttr = {
  key: string;
  type: 'string';
  size: number;
  required: boolean;
};
type BoolAttr = { key: string; type: 'boolean'; required: boolean };
type Attr = StringAttr | BoolAttr;

async function ensureCollection(collectionId: string) {
  const schema = COLLECTION_SCHEMAS[collectionId as keyof typeof COLLECTION_SCHEMAS];
  if (!schema) return;

  try {
    await databases.getCollection(APPWRITE_DATABASE_ID, collectionId);
    console.log(`✓ collection "${collectionId}" exists`);
  } catch {
    await databases.createCollection(
      APPWRITE_DATABASE_ID,
      collectionId,
      schema.name,
      [Permission.read(Role.users()), Permission.create(Role.users())],
      true,
      true
    );
    console.log(`+ created collection "${collectionId}"`);
    await sleep(1500);
  }

  for (const attr of schema.attributes as readonly Attr[]) {
    try {
      if (attr.type === 'string') {
        await databases.createStringAttribute(
          APPWRITE_DATABASE_ID,
          collectionId,
          attr.key,
          attr.size,
          attr.required
        );
        console.log(`  + attribute ${collectionId}.${attr.key} (string)`);
      } else if (attr.type === 'boolean') {
        await databases.createBooleanAttribute(
          APPWRITE_DATABASE_ID,
          collectionId,
          attr.key,
          attr.required
        );
        console.log(`  + attribute ${collectionId}.${attr.key} (boolean)`);
      }
      await sleep(500);
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      if (!message.includes('already exists')) {
        console.warn(`  ! attribute ${collectionId}.${attr.key}: ${message}`);
      }
    }
  }

  await sleep(2000);

  for (const index of schema.indexes) {
    try {
      await databases.createIndex(
        APPWRITE_DATABASE_ID,
        collectionId,
        index.key,
        index.type === 'unique' ? IndexType.Unique : IndexType.Key,
        index.attributes
      );
      console.log(`  + index ${collectionId}.${index.key}`);
      await sleep(500);
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      if (!message.includes('already exists')) {
        console.warn(`  ! index ${collectionId}.${index.key}: ${message}`);
      }
    }
  }
}

async function main() {
  console.log('Setting up Appwrite for Macro (Vercel backend)…');
  console.log(`  endpoint: ${endpoint}`);
  console.log(`  project:  ${projectId}`);

  await ensureDatabase();
  await ensureStorageBucket();

  for (const collectionId of Object.values(COLLECTIONS)) {
    await ensureCollection(collectionId);
  }

  console.log('\nDone. Set these env vars on Vercel:');
  console.log(`  APPWRITE_DATABASE_ID=${APPWRITE_DATABASE_ID}`);
  console.log(`  APPWRITE_STORAGE_BUCKET_ID=${APPWRITE_STORAGE_BUCKET_ID}`);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
