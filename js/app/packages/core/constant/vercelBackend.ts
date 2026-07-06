/** When true, the app uses Vercel serverless `/api/*` routes + Appwrite instead of Rust microservices. */
export const USE_VERCEL_BACKEND =
  import.meta.env.VITE_VERCEL_BACKEND === 'true';

/** Base URL for Vercel API routes (same origin). */
export const VERCEL_API_HOST = '/api';
