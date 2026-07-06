const MISTRAL_BASE_URL = 'https://api.mistral.ai/v1';

function requireMistralKey(): string {
  const key = process.env.MISTRAL_API_KEY;
  if (!key) {
    throw new Error('Missing required environment variable: MISTRAL_API_KEY');
  }
  return key;
}

/** Strip `provider/` prefix from frontend model ids. */
export function toMistralModel(model: string): string {
  const slash = model.indexOf('/');
  return slash >= 0 ? model.slice(slash + 1) : model;
}

type MistralMessage = {
  role: 'system' | 'user' | 'assistant';
  content: string;
};

type ChatCompletionOptions = {
  model: string;
  messages: MistralMessage[];
  maxTokens?: number;
  stream?: boolean;
};

export async function mistralChatCompletion(
  options: ChatCompletionOptions & { stream?: false }
): Promise<Response>;
export async function mistralChatCompletion(
  options: ChatCompletionOptions & { stream: true }
): Promise<Response>;
export async function mistralChatCompletion(
  options: ChatCompletionOptions
): Promise<Response> {
  const response = await fetch(`${MISTRAL_BASE_URL}/chat/completions`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      Authorization: `Bearer ${requireMistralKey()}`,
    },
    body: JSON.stringify({
      model: toMistralModel(options.model),
      messages: options.messages,
      max_tokens: options.maxTokens ?? 4096,
      stream: options.stream ?? false,
    }),
  });

  if (!response.ok) {
    const text = await response.text();
    throw new Error(`Mistral API error ${response.status}: ${text}`);
  }

  return response;
}
