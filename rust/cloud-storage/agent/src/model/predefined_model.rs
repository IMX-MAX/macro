//! Predefined Mistral models for the backend.
//!
//! Models are _not_ strictly verified. This is intentional so that we
//! can route to any <provider>/<model-id>
use crate::model::types::Model;
use serde::Serialize;
use utoipa::ToSchema;

static MISTRAL: &str = "mistral";

/// This type is **serialize-only**: every variant's wire form is the
/// provider's **api id** — the exact string the API (and the model router)
/// expects.
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, ToSchema, Default)]
pub enum PredefinedModel {
    /// Best available model (currently Mistral Large)
    #[default]
    #[serde(rename = "mistral-large-latest")]
    Smart,
    /// Fastest available model (currently Mistral Small)
    #[serde(rename = "mistral-small-latest")]
    Fast,
    /// Mistral Large (latest)
    #[serde(rename = "mistral-large-latest")]
    Large,
    /// Mistral Medium (latest)
    #[serde(rename = "mistral-medium-latest")]
    Medium,
    /// Mistral Small (latest)
    #[serde(rename = "mistral-small-latest")]
    Small,
    /// Codestral (code-specialized)
    #[serde(rename = "codestral-latest")]
    Codestral,
    /// Retired or unrecognized model, routes to the default
    #[serde(rename = "mistral-large-latest")]
    Retired,
}

impl From<PredefinedModel> for super::types::Model<'static> {
    fn from(model: PredefinedModel) -> Self {
        let name = match model {
            PredefinedModel::Smart | PredefinedModel::Retired => "mistral-large-latest",
            PredefinedModel::Large => "mistral-large-latest",
            PredefinedModel::Medium => "mistral-medium-latest",
            PredefinedModel::Fast | PredefinedModel::Small => "mistral-small-latest",
            PredefinedModel::Codestral => "codestral-latest",
        };
        super::types::Model {
            provider: std::borrow::Cow::Borrowed(MISTRAL),
            name: std::borrow::Cow::Borrowed(name),
        }
    }
}

impl PredefinedModel {
    /// Returns `additional_params` JSON for model-specific configuration.
    ///
    /// Mistral models use the OpenAI-compatible Chat Completions API and don't
    /// require special thinking/reasoning parameters.
    pub fn thinking_params(&self) -> serde_json::Value {
        serde_json::json!({})
    }

    /// Context window size in tokens.
    pub fn context_window(&self) -> u64 {
        match self {
            Self::Smart | Self::Large | Self::Retired => 128_000,
            Self::Medium => 128_000,
            Self::Fast | Self::Small => 128_000,
            Self::Codestral => 256_000,
        }
    }
}

impl std::fmt::Display for PredefinedModel {
    /// Displays the provider-qualified id (`provider/name`) the router routes on.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let model: Model = (*self).into();
        write!(f, "{}", model)
    }
}
