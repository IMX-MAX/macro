//! Model availability for chat, gated by the user's plan.
//!
//! Free (non-professional) users may use only [`FREE_MODEL`]; professional
//! users may use every model in [`CHAT_MODELS`].

/// The chat models offered to users, best-first.
pub const CHAT_MODELS: &[&str] = &[
    "mistral/mistral-large-latest",
    "mistral/mistral-medium-latest",
    "mistral/mistral-small-latest",
    "mistral/codestral-latest",
];

/// The only model available to free (non-professional) users.
pub const FREE_MODEL: &str = "mistral/mistral-small-latest";
