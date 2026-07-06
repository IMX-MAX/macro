import type { VercelRequest, VercelResponse } from '@vercel/node';
import { requireAuth } from '../_lib/auth.js';
import {
  getChat,
  listChatMessages,
  softDeleteChat,
  toGetChatResponse,
  updateChat,
} from '../_lib/chat-store.js';
import {
  handleError,
  handleOptions,
  json,
  methodNotAllowed,
} from '../_lib/responses.js';

/** GET/PATCH/DELETE /api/chats/:id */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  const id = req.query.id as string | undefined;
  if (!id) {
    return json(res, 400, { error: 'Missing chat id' });
  }

  try {
    const user = await requireAuth(req);
    const chat = await getChat(id);

    if (!chat || chat.deletedAt) {
      return json(res, 404, { error: 'Chat not found' });
    }

    if (chat.userId !== user.id) {
      return json(res, 403, { error: 'Forbidden' });
    }

    if (req.method === 'GET') {
      const messages = await listChatMessages(id);
      return json(res, 200, toGetChatResponse(chat, messages));
    }

    if (req.method === 'PATCH') {
      const body = (req.body ?? {}) as Record<string, unknown>;
      const patch: Record<string, unknown> = {};
      if (body.name !== undefined) patch.name = String(body.name);
      if (body.projectId !== undefined) patch.projectId = String(body.projectId);
      if (body.model !== undefined) patch.model = String(body.model);

      const updated = await updateChat(id, patch);
      const messages = await listChatMessages(id);
      return json(res, 200, toGetChatResponse(updated, messages));
    }

    if (req.method === 'DELETE') {
      await softDeleteChat(id);
      return res.status(200).end();
    }

    return methodNotAllowed(res, ['GET', 'PATCH', 'DELETE', 'OPTIONS']);
  } catch (error) {
    return handleError(res, error);
  }
}
