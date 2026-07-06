import type { VercelRequest, VercelResponse } from '@vercel/node';
import { requireAuth } from '../_lib/auth.js';
import { getChat } from '../_lib/chat-store.js';
import {
  handleError,
  handleOptions,
  json,
  methodNotAllowed,
} from '../_lib/responses.js';

/** POST /api/preview — batch chat preview cards. */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  if (req.method !== 'POST') {
    return methodNotAllowed(res, ['POST', 'OPTIONS']);
  }

  try {
    const user = await requireAuth(req);
    const body = (req.body ?? {}) as Record<string, unknown>;
    const chatIds = Array.isArray(body.chat_ids)
      ? body.chat_ids.map(String)
      : [];

    const previews = await Promise.all(
      chatIds.map(async (chatId) => {
        const chat = await getChat(chatId);
        if (!chat || chat.deletedAt) {
          return { type: 'does_not_exist' as const, chat_id: chatId };
        }
        if (chat.userId !== user.id) {
          return { type: 'no_access' as const, chat_id: chatId };
        }
        return {
          type: 'access' as const,
          chat_id: chat.id,
          chat_name: chat.name,
          owner: chat.userId,
          updated_at: chat.updatedAt,
        };
      })
    );

    return json(res, 200, { previews });
  } catch (error) {
    return handleError(res, error);
  }
}
