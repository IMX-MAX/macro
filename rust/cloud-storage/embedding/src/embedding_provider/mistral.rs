//! [`EmbeddingModel`] backed by Mistral's embeddings API.
//!
//! Uses Mistral's OpenAI-compatible endpoint at `https://api.mistral.ai/v1`.

use std::borrow::Cow;

use anyhow::Context;
use async_openai::{
    Client,
    config::OpenAIConfig,
    types::embeddings::{CreateEmbeddingRequestArgs, EmbeddingInput},
};

use crate::{Embeddable, Embedding, EmbeddingModel, LabeledEmbedding, SearchKey};

/// Number of dimensions produced by [`EMBEDDING_MODEL`].
pub const DIMS: usize = 1024;

/// The Mistral model used to produce embeddings.
pub const EMBEDDING_MODEL: &str = "mistral-embed";

/// Maximum characters of any single input sent to the embeddings API.
const MAX_INPUT_CHARS: usize = 8000;

/// Truncates `text` to at most [`MAX_INPUT_CHARS`] characters, on a character
/// boundary, returning it unchanged when it already fits.
fn truncate_for_embedding(text: &str) -> Cow<'_, str> {
    if text.chars().count() <= MAX_INPUT_CHARS {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(text.chars().take(MAX_INPUT_CHARS).collect())
    }
}

/// Mistral API base URL (OpenAI-compatible).
const MISTRAL_BASE_URL: &str = "https://api.mistral.ai/v1";

/// An [`EmbeddingModel`] that calls Mistral's embeddings API.
pub struct MistralEmbed {
    client: Client<OpenAIConfig>,
}

impl MistralEmbed {
    /// Creates an embedder authenticated with `api_key`.
    pub fn new(api_key: impl Into<String>) -> Self {
        let config = OpenAIConfig::new()
            .with_api_key(api_key)
            .with_api_base(MISTRAL_BASE_URL);
        Self {
            client: Client::with_config(config),
        }
    }

    /// Creates an embedder from a pre-configured client.
    pub fn with_client(client: Client<OpenAIConfig>) -> Self {
        Self { client }
    }
}

impl EmbeddingModel<DIMS> for MistralEmbed {
    async fn embed(
        &self,
        content: &(dyn Embeddable + Sync),
    ) -> anyhow::Result<Vec<LabeledEmbedding<'static, DIMS>>> {
        let fields: Vec<(SearchKey, String)> = content
            .embedding_content()
            .into_iter()
            .map(|(key, text)| (key, truncate_for_embedding(text.as_ref()).into_owned()))
            .collect();

        if fields.is_empty() {
            return Ok(Vec::new());
        }

        let request = CreateEmbeddingRequestArgs::default()
            .model(EMBEDDING_MODEL)
            .input(EmbeddingInput::StringArray(
                fields.iter().map(|(_, text)| text.clone()).collect(),
            ))
            .build()?;

        let response = self.client.embeddings().create(request).await?;

        if response.data.len() != fields.len() {
            anyhow::bail!(
                "Mistral returned {} embeddings for {} inputs",
                response.data.len(),
                fields.len(),
            );
        }

        let mut vectors: Vec<Option<Vec<f32>>> = (0..fields.len()).map(|_| None).collect();
        for embedding in response.data {
            let index = embedding.index as usize;
            let slot = vectors
                .get_mut(index)
                .with_context(|| format!("Mistral returned out-of-range index {index}"))?;
            *slot = Some(embedding.embedding);
        }

        fields
            .into_iter()
            .zip(vectors)
            .map(|((search_key, content), vector)| {
                let vector = vector.context("Mistral omitted an embedding for an input")?;
                let embedding: Embedding<DIMS> = vector.try_into().map_err(|v: Vec<f32>| {
                    anyhow::anyhow!("expected {DIMS} dimensions, got {}", v.len())
                })?;
                Ok(LabeledEmbedding {
                    search_key,
                    content: Cow::Owned(content),
                    embedding,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_short_input_borrowed() {
        assert!(matches!(
            truncate_for_embedding("short task body"),
            Cow::Borrowed(_)
        ));
    }

    #[test]
    fn truncates_long_input_to_char_cap() {
        let long = "a".repeat(MAX_INPUT_CHARS + 500);
        let truncated = truncate_for_embedding(&long);
        assert_eq!(truncated.chars().count(), MAX_INPUT_CHARS);
    }

    #[test]
    fn truncates_multibyte_input_on_char_boundary() {
        let long = "🎉".repeat(MAX_INPUT_CHARS + 10);
        let truncated = truncate_for_embedding(&long);
        assert_eq!(truncated.chars().count(), MAX_INPUT_CHARS);
        assert!(truncated.chars().all(|c| c == '🎉'));
    }
}
