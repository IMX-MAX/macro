//! Model routing.
//!
//! Routing turns a `provider/model` api id into a runnable agent and owns the
//! provider fan-out so the rest of the crate stays provider-agnostic:
//!
//! - [`RoutedModel`] — the routed id bound to its provider client. Uses
//!   OpenAI-compatible Chat Completions API for all providers (Mistral, etc.).
//! - [`ProviderAgent`] — a built rig agent. Its [`run_stream`](ProviderAgent::run_stream)
//!   matches internally, so callers hold one type and never fan out.
//!
//! Ids are addressed as `provider/model` (e.g. `mistral/mistral-large-latest`);
//! routing picks the provider from the segment, never by sniffing the id.
//! Unroutable ids fall back to the default model.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use ai_toolset::{RequestContext, SearchableTool};
use ai_usage::{UsageContext, UsageRecorder};
use futures::StreamExt;
use macro_env_var::env_var;
use rig_core::agent::{Agent, AgentBuilder, MultiTurnStreamItem};
use rig_core::completion::{CompletionModel, GetTokenUsage};
use rig_core::message::Message;
use rig_core::providers::openai;
use rig_core::streaming::{StreamedAssistantContent, StreamingPrompt};
use rig_core::tool::server::ToolServerHandle;

use super::PredefinedModel;
use super::openai::OpenAiChatCompletionsModel;
use super::types::Model;
use crate::error::AgentError;
use crate::hook::{RegisterFn, StreamBridge, ToolRouter};
use crate::stream::{ChatCompletionStream, StreamPart};

env_var! {
    struct ApiKeys {
        MistralApiKey
    }
}

/// Provider segment for Mistral.
const MISTRAL_PROVIDER: &str = "mistral";
/// Mistral inference endpoint (OpenAI-compatible Chat Completions API).
const MISTRAL_BASE_URL: &str = "https://api.mistral.ai/v1";

/// A routed model id bound to the provider client that serves it.
pub(crate) enum RoutedModel<'a> {
    /// A model on an OpenAI-compatible Chat Completions API.
    OpenAiChatCompletions(OpenAiChatCompletionsModel<'a>),
}

impl<'a> RoutedModel<'a> {
    /// Build the rig agent for this model, applying provider-specific thinking
    /// config. Pure construction — no model call is made here.
    pub(crate) fn into_agent(
        self,
        handle: ToolServerHandle,
        system_prompt: &str,
        max_turns: usize,
        max_tokens: u64,
    ) -> ProviderAgent {
        match self {
            RoutedModel::OpenAiChatCompletions(m) => {
                let thinking = m.thinking_params();
                ProviderAgent::OpenAiChatCompletions(build_agent(
                    m.completion(),
                    thinking,
                    handle,
                    system_prompt,
                    max_turns,
                    max_tokens,
                ))
            }
        }
    }
}

/// A built rig agent bound to the provider serving the session's model.
///
/// All providers use the OpenAI-compatible Chat Completions API, so there's
/// a single concrete type.
pub(crate) enum ProviderAgent {
    /// An agent over the OpenAI Chat Completions model.
    OpenAiChatCompletions(Agent<openai::completion::CompletionModel>),
    /// A test-only agent over an arbitrary completion model (e.g. a scripted
    /// fake), type-erased so the enum itself stays non-generic.
    #[cfg(test)]
    Test(Box<dyn DynStreamAgent>),
}

impl ProviderAgent {
    /// Run the agentic loop and adapt rig's stream into the provider-agnostic
    /// [`StreamPart`] stream consumed by DCS.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn run_stream(
        &self,
        prompt: Message,
        history: Vec<Message>,
        max_turns: usize,
        routing: ToolRouter,
        loaded_buffer: Arc<Mutex<Vec<SearchableTool>>>,
        register_loaded: RegisterFn,
        recorder: Arc<dyn UsageRecorder>,
        usage_ctx: UsageContext,
        model: String,
        request_context: RequestContext,
    ) -> ChatCompletionStream<'static> {
        match self {
            ProviderAgent::OpenAiChatCompletions(agent) => {
                drive_stream(
                    agent,
                    prompt,
                    history,
                    max_turns,
                    routing,
                    loaded_buffer,
                    register_loaded,
                    recorder,
                    usage_ctx,
                    model,
                    request_context.clone(),
                )
                .await
            }
            #[cfg(test)]
            ProviderAgent::Test(agent) => {
                agent
                    .run_stream_dyn(
                        prompt,
                        history,
                        max_turns,
                        routing,
                        loaded_buffer,
                        register_loaded,
                        recorder,
                        usage_ctx,
                        model,
                        request_context.clone(),
                    )
                    .await
            }
        }
    }
}

/// Routes model api-id strings to the provider client that serves them.
///
/// Holds a registry of OpenAI-compatible Chat Completions clients keyed by
/// provider name. The built-in [`MISTRAL_PROVIDER`] always uses Mistral's
/// endpoint; register additional compatible providers with
/// [`with_openai_provider`](Self::with_openai_provider).
#[derive(Clone)]
pub struct ModelRouter {
    openai_compatible: HashMap<String, Arc<openai::CompletionsClient>>,
}

impl ModelRouter {
    /// Build a router with no providers registered yet.
    pub fn new() -> Self {
        Self {
            openai_compatible: HashMap::new(),
        }
    }

    /// Build a router with Mistral from the environment.
    ///
    /// Requires `MISTRAL_API_KEY`. Chain
    /// [`with_openai_provider`](Self::with_openai_provider) to add more.
    pub fn try_from_env() -> Result<Self, AgentError> {
        let env = ApiKeys::new()?;
        Self::new().with_openai_provider(
            MISTRAL_PROVIDER,
            MISTRAL_BASE_URL,
            &env.mistral_api_key,
        )
    }

    /// The process-wide full router, built from the environment on first use.
    pub(crate) fn shared() -> Result<&'static ModelRouter, AgentError> {
        static ROUTER: OnceLock<ModelRouter> = OnceLock::new();
        if let Some(router) = ROUTER.get() {
            return Ok(router);
        }
        let router = Self::try_from_env()?;
        Ok(ROUTER.get_or_init(|| router))
    }

    /// Register an already-built OpenAI-compatible Chat Completions client under
    /// `provider`.
    pub fn with_openai_client(
        mut self,
        provider: impl Into<String>,
        client: openai::CompletionsClient,
    ) -> Self {
        self.openai_compatible
            .insert(provider.into(), Arc::new(client));
        self
    }

    /// Register an OpenAI-compatible Chat Completions provider from a base URL
    /// and key.
    pub fn with_openai_provider(
        self,
        provider: impl Into<String>,
        base_url: &str,
        api_key: &str,
    ) -> Result<Self, AgentError> {
        let client = openai::CompletionsClient::builder()
            .api_key(api_key)
            .base_url(base_url)
            .build()?;
        Ok(self.with_openai_client(provider, client))
    }

    /// Route + build the agent in one step, falling back to the default model on
    /// an unroutable id.
    pub(crate) fn agent(
        &self,
        model: &str,
        handle: ToolServerHandle,
        system_prompt: &str,
        max_turns: usize,
        max_tokens: u64,
    ) -> ProviderAgent {
        self.route_or_default(model)
            .into_agent(handle, system_prompt, max_turns, max_tokens)
    }

    /// Route a `provider/model` id to the provider that serves it.
    pub(crate) fn route<'a>(&self, model: &'a str) -> Result<RoutedModel<'a>, AgentError> {
        let parsed = Model::try_from(model)?;

        if let Some(client) = self.openai_compatible.get(parsed.provider()) {
            let client = Arc::clone(client);
            return Ok(RoutedModel::OpenAiChatCompletions(
                OpenAiChatCompletionsModel::new(parsed, client),
            ));
        }
        Err(AgentError::UnknownModel(model.to_string()))
    }

    /// Route `model`, falling back to the default model on an unroutable id.
    pub(crate) fn route_or_default<'a>(&self, model: &'a str) -> RoutedModel<'a> {
        self.route(model).unwrap_or_else(|_| self.default_model())
    }

    /// The default model: Mistral serving [`PredefinedModel::default`].
    fn default_model(&self) -> RoutedModel<'static> {
        let model = Model {
            provider: Cow::Borrowed(MISTRAL_PROVIDER),
            name: Cow::Owned(PredefinedModel::default().to_string()),
        };
        let client = self
            .openai_compatible
            .get(MISTRAL_PROVIDER)
            .cloned()
            .unwrap_or_else(|| {
                panic!("Mistral provider not registered — call try_from_env() first")
            });
        RoutedModel::OpenAiChatCompletions(OpenAiChatCompletionsModel::new(model, client))
    }
}

/// Build a rig agent from a completion model and per-session config.
fn build_agent<M: CompletionModel>(
    model: M,
    thinking: Option<serde_json::Value>,
    handle: ToolServerHandle,
    system_prompt: &str,
    max_turns: usize,
    max_tokens: u64,
) -> Agent<M> {
    let mut builder = AgentBuilder::new(model)
        .tool_server_handle(handle)
        .default_max_turns(max_turns)
        .max_tokens(max_tokens)
        .preamble(system_prompt);
    if let Some(params) = thinking {
        builder = builder.additional_params(params);
    }
    builder.build()
}

/// Run the agentic loop on `agent` and adapt rig's stream into the
/// provider-agnostic [`StreamPart`] stream consumed by DCS.
#[allow(clippy::too_many_arguments)]
async fn drive_stream<M>(
    agent: &Agent<M>,
    prompt: Message,
    history: Vec<Message>,
    max_turns: usize,
    routing: ToolRouter,
    loaded_buffer: Arc<Mutex<Vec<SearchableTool>>>,
    register_loaded: RegisterFn,
    recorder: Arc<dyn UsageRecorder>,
    usage_ctx: UsageContext,
    model: String,
    request_context: RequestContext,
) -> ChatCompletionStream<'static>
where
    M: CompletionModel + 'static,
    M::StreamingResponse: GetTokenUsage + Send + Sync,
{
    let (bridge, mut rx) = StreamBridge::channel(
        routing,
        loaded_buffer,
        register_loaded,
        request_context.cancel.clone(),
    );
    let driver_tx = bridge.sender();

    let mut rig_stream = agent
        .stream_prompt(prompt)
        .with_history(history)
        .multi_turn(max_turns)
        .with_hook(bridge)
        .await;

    let driver = tokio::spawn(async move {
        let mut thinking_buf = String::new();

        while let Some(item) = rig_stream.next().await {
            match item {
                Ok(MultiTurnStreamItem::StreamAssistantItem(
                    StreamedAssistantContent::ReasoningDelta { reasoning, .. },
                )) => {
                    thinking_buf.push_str(&reasoning);
                }
                other => {
                    if !thinking_buf.is_empty() {
                        let _ = driver_tx
                            .send(Ok(StreamPart::Thinking(std::mem::take(&mut thinking_buf))));
                    }
                    match other {
                        Ok(MultiTurnStreamItem::FinalResponse(final_resp)) => {
                            let usage = final_resp.usage();
                            recorder.record(usage_ctx.clone().into_event(
                                model.clone(),
                                usage.input_tokens,
                                usage.output_tokens,
                            ));
                            let _ = driver_tx.send(Ok(StreamPart::Usage(crate::stream::Usage {
                                input_tokens: usage.input_tokens,
                                output_tokens: usage.output_tokens,
                            })));
                        }
                        Err(e) => {
                            let _ = driver_tx.send(Err(AgentError::Streaming(e)));
                        }
                        _ => {}
                    }
                }
            }
        }
        if !thinking_buf.is_empty() {
            let _ = driver_tx.send(Ok(StreamPart::Thinking(std::mem::take(&mut thinking_buf))));
        }
    });

    struct AbortOnDrop(tokio::task::JoinHandle<()>);
    impl Drop for AbortOnDrop {
        fn drop(&mut self) {
            self.0.abort();
        }
    }
    let guard = AbortOnDrop(driver);

    let stream = async_stream::stream! {
        let _guard = guard;
        while let Some(part) = rx.recv().await {
            yield part;
        }
    };

    Box::pin(stream)
}

/// Test-only type erasure so [`ProviderAgent`] can hold an arbitrary
/// [`Agent<M>`] (e.g. a scripted fake model) without the enum becoming generic.
#[cfg(test)]
pub(crate) trait DynStreamAgent: Send + Sync {
    #[allow(clippy::too_many_arguments)]
    fn run_stream_dyn<'a>(
        &'a self,
        prompt: Message,
        history: Vec<Message>,
        max_turns: usize,
        routing: ToolRouter,
        loaded_buffer: Arc<Mutex<Vec<SearchableTool>>>,
        register_loaded: RegisterFn,
        recorder: Arc<dyn UsageRecorder>,
        usage_ctx: UsageContext,
        model: String,
        request_context: RequestContext,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = ChatCompletionStream<'static>> + Send + 'a>,
    >;
}

#[cfg(test)]
impl<M> DynStreamAgent for Agent<M>
where
    M: CompletionModel + 'static,
    M::StreamingResponse: GetTokenUsage + Send + Sync,
{
    fn run_stream_dyn<'a>(
        &'a self,
        prompt: Message,
        history: Vec<Message>,
        max_turns: usize,
        routing: ToolRouter,
        loaded_buffer: Arc<Mutex<Vec<SearchableTool>>>,
        register_loaded: RegisterFn,
        recorder: Arc<dyn UsageRecorder>,
        usage_ctx: UsageContext,
        model: String,
        request_context: RequestContext,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = ChatCompletionStream<'static>> + Send + 'a>,
    > {
        Box::pin(drive_stream(
            self,
            prompt,
            history,
            max_turns,
            routing,
            loaded_buffer,
            register_loaded,
            recorder,
            usage_ctx,
            model,
            request_context,
        ))
    }
}

#[cfg(test)]
impl ProviderAgent {
    /// Build a test-only [`ProviderAgent`] backed by `model` (a fake completion
    /// model), wired through the same [`build_agent`] used in production.
    pub(crate) fn test<M>(
        model: M,
        system_prompt: &str,
        max_turns: usize,
        max_tokens: u64,
        handle: ToolServerHandle,
    ) -> Self
    where
        M: CompletionModel + 'static,
        M::StreamingResponse: GetTokenUsage + Send + Sync,
    {
        ProviderAgent::Test(Box::new(build_agent(
            model,
            None,
            handle,
            system_prompt,
            max_turns,
            max_tokens,
        )))
    }
}
