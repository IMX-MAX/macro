import type { VercelRequest, VercelResponse } from '@vercel/node';
import { requireAuth } from '../_lib/auth.js';
import { mistralChatCompletion, toMistralModel } from '../_lib/mistral.js';
import {
  handleError,
  handleOptions,
  json,
  methodNotAllowed,
} from '../_lib/responses.js';

/** POST /api/chat/completions — OpenAI-compatible proxy to Mistral. */
export default async function handler(req: VercelRequest, res: VercelResponse) {
  if (handleOptions(req, res)) return;

  if (req.method !== 'POST') {
    return methodNotAllowed(res, ['POST', 'OPTIONS']);
  }

  try {
    await requireAuth(req);
    const body = (req.body ?? {}) as Record<string, unknown>;
    const messages = Array.isArray(body.messages) ? body.messages : [];
    const model = String(body.model ?? 'mistral-small-latest');

    const mistralResponse = await mistralChatCompletion({
      model,
      messages: messages.map((msg) => {
        const m = msg as Record<string, unknown>;
        return {
          role: String(m.role ?? 'user') as 'system' | 'user' | 'assistant',
          content: String(m.content ?? ''),
        };
      }),
      maxTokens: typeof body.max_tokens === 'number' ? body.max_tokens : 256,
      stream: false,
    });

    const data = await mistralResponse.json();

    // Normalize model id in response for frontend callers.
    if (data.model) {
      data.model = toMistralModel(model);
    }

    return json(res, 200, data);
  } catch (error) {
    return handleError(res, error);
  }
}
