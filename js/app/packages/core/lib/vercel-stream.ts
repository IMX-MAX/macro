import { SERVER_HOSTS } from '@core/constant/servers';
import type { HttpSendChatMessageRequest } from '@service-cognition/generated/schemas/httpSendChatMessageRequest';
import type { ChatStream } from '@service-cognition/generated/schemas';
import type { ChatMessageStream } from '@service-connection/stream';
import { getMacroApiToken } from '@service-auth/fetch';
import { createSignal } from 'solid-js';

type StreamMeta = {
  chat_id: string;
  message_id: string;
  stream_id: string;
};

type SendBody = HttpSendChatMessageRequest;

type SseEvent = {
  event: string;
  data: string;
};

function parseSseBuffer(buffer: string): { events: SseEvent[]; remainder: string } {
  const events: SseEvent[] = [];
  const blocks = buffer.split('\n\n');
  const remainder = blocks.pop() ?? '';

  for (const block of blocks) {
    if (!block.trim()) continue;
    let event = 'message';
    let data = '';
    for (const line of block.split('\n')) {
      if (line.startsWith('event:')) {
        event = line.slice(6).trim();
      } else if (line.startsWith('data:')) {
        data += line.slice(5).trim();
      }
    }
    if (data) {
      events.push({ event, data });
    }
  }

  return { events, remainder };
}

function waitForMeta(
  getMeta: () => StreamMeta | undefined,
  timeoutMs = 30_000
): Promise<StreamMeta> {
  return new Promise((resolve, reject) => {
    const start = Date.now();
    const check = () => {
      const meta = getMeta();
      if (meta) {
        resolve(meta);
        return;
      }
      if (Date.now() - start > timeoutMs) {
        reject(new Error('Timed out waiting for stream metadata'));
        return;
      }
      setTimeout(check, 10);
    };
    check();
  });
}

/**
 * Drain an SSE chat response without wiring it to the UI — used for background
 * sends from the soup/home chat inputs.
 */
export async function drainVercelStreamChatMessage(
  body: SendBody
): Promise<StreamMeta | null> {
  const token = await getMacroApiToken();
  if (!token) return null;

  const response = await fetch(
    `${SERVER_HOSTS['cognition-service']}/stream/chat/message`,
    {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Authorization: `Bearer ${token}`,
        Accept: 'text/event-stream',
      },
      body: JSON.stringify(body),
    }
  );

  if (!response.ok) return null;

  const reader = response.body?.getReader();
  if (!reader) return null;

  const decoder = new TextDecoder();
  let buffer = '';
  let meta: StreamMeta | undefined;

  while (true) {
    const { done, value } = await reader.read();
    if (done) break;

    buffer += decoder.decode(value, { stream: true });
    const { events, remainder } = parseSseBuffer(buffer);
    buffer = remainder;

    for (const { event, data } of events) {
      if (event === 'meta') {
        meta = JSON.parse(data) as StreamMeta;
      }
    }
  }

  return meta ?? null;
}

/**
 * Send a chat message on the Vercel backend and consume the SSE response
 * as a SolidJS stream compatible with the existing chat UI.
 */
export async function sendVercelStreamChatMessage(
  body: SendBody
): Promise<
  | { stream: ChatMessageStream; chat_id: string }
  | { error: true; paymentError?: boolean }
> {
  const token = await getMacroApiToken();
  if (!token) {
    return { error: true };
  }

  const [messages, setMessages] = createSignal<ChatStream[]>([]);
  const [isDone, setIsDone] = createSignal(false);
  let meta: StreamMeta | undefined;

  const response = await fetch(
    `${SERVER_HOSTS['cognition-service']}/stream/chat/message`,
    {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Authorization: `Bearer ${token}`,
        Accept: 'text/event-stream',
      },
      body: JSON.stringify(body),
    }
  );

  if (!response.ok) {
    return { error: true };
  }

  const reader = response.body?.getReader();
  if (!reader) {
    return { error: true };
  }

  const decoder = new TextDecoder();
  let buffer = '';

  void (async () => {
    try {
      while (true) {
        const { done, value } = await reader.read();
        if (done) break;

        buffer += decoder.decode(value, { stream: true });
        const { events, remainder } = parseSseBuffer(buffer);
        buffer = remainder;

        for (const { event, data } of events) {
          if (event === 'meta') {
            meta = JSON.parse(data) as StreamMeta;
          } else if (event === 'chunk') {
            const chunk = JSON.parse(data) as ChatStream;
            if (chunk.type === 'stream_end') {
              setIsDone(true);
            } else {
              setMessages((prev) => [...prev, chunk]);
            }
          } else if (event === 'error') {
            setIsDone(true);
          }
        }
      }
    } catch (error) {
      console.error('[vercel-stream]', error);
    } finally {
      setIsDone(true);
    }
  })();

  try {
    const resolvedMeta = await waitForMeta(() => meta);
    return {
      chat_id: resolvedMeta.chat_id,
      stream: {
        data: messages,
        isDone,
        id: () => ({
          entity_id: resolvedMeta.chat_id,
          stream_id: resolvedMeta.stream_id,
          entity_type: 'chat' as const,
        }),
      },
    };
  } catch {
    return { error: true };
  }
}
