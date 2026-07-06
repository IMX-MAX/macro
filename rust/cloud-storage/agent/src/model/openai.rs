use std::sync::Arc;

use crate::model::types::Model;
use rig_core::{client::CompletionClient, providers::openai};

/// A model served over the OpenAI-compatible **Chat Completions** API.
///
/// All providers (Mistral, etc.) differ only by the
/// [`CompletionsClient`](openai::CompletionsClient)'s base URL and key, never
/// by Rust type, so routing can hold any number of them without new variants.
/// Which provider serves an id is decided by routing (the `provider/…`
/// segment), so there is no id classification here.
pub struct OpenAiChatCompletionsModel<'a> {
    model: Model<'a>,
    client: Arc<openai::CompletionsClient>,
}

impl<'a> OpenAiChatCompletionsModel<'a> {
    /// Bind `model` to the client that serves it.
    pub fn new(model: Model<'a>, client: Arc<openai::CompletionsClient>) -> Self {
        Self { model, client }
    }

    /// The rig completion model for this id.
    pub fn completion(&self) -> openai::completion::CompletionModel {
        self.client.completion_model(self.model.name().to_string())
    }

    /// Best-effort reasoning config, flattened into the request by rig, or
    /// `None` if the model doesn't support it.
    ///
    /// Mistral models don't require special reasoning parameters in the
    /// Chat Completions API.
    pub fn thinking_params(&self) -> Option<serde_json::Value> {
        None
    }
}
