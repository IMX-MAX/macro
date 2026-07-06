use crate::model::router::*;
use rig_core::providers::openai;

fn test_router() -> ModelRouter {
    let mistral = openai::CompletionsClient::builder()
        .api_key("test-mistral-key")
        .base_url("https://api.mistral.ai/v1")
        .build()
        .unwrap();

    ModelRouter::new().with_openai_client("mistral", mistral)
}

#[test]
fn mistral_provider_routes_to_chat_completions() {
    let router = test_router();

    assert!(matches!(
        router.route("mistral/mistral-large-latest").unwrap(),
        RoutedModel::OpenAiChatCompletions(_)
    ));
}

#[test]
fn default_model_routes_to_mistral() {
    let router = test_router();

    assert!(matches!(
        router.route_or_default("unknown/model"),
        RoutedModel::OpenAiChatCompletions(_)
    ));
}
