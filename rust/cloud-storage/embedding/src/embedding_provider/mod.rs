//! Concrete [`EmbeddingModel`](crate::EmbeddingModel) implementations.

/// Mistral embeddings provider (primary).
pub mod mistral;
/// OpenAI embeddings provider (deprecated, use mistral instead).
pub mod openai;
