//! Appwrite adapter for the MCP OAuth broker.

use anyhow::Context;
use std::sync::Arc;
use tracing::Instrument;

use crate::domain::{
    models::RefreshToken,
    ports::{OAuthProvider, TokenPairFuture},
};

/// Appwrite-backed OAuth provider for the MCP auth proxy.
#[derive(Clone)]
pub struct AppwriteOAuthProvider {
    client: Arc<appwrite::AppwriteClient>,
}

impl AppwriteOAuthProvider {
    /// Creates a provider from the Appwrite client.
    #[tracing::instrument(skip(client), err)]
    pub async fn new(client: appwrite::AppwriteClient) -> anyhow::Result<Self> {
        tracing::debug!("initialized Appwrite OAuth provider for MCP");
        Ok(Self {
            client: Arc::new(client),
        })
    }
}

impl OAuthProvider for AppwriteOAuthProvider {
    #[tracing::instrument(skip(self), err)]
    fn construct_authorize_url(&self, state: &str) -> anyhow::Result<String> {
        appwrite::oauth::construct_authorize_url(&self.client, state)
    }

    fn exchange_authorization_code<'a>(&'a self, code: &'a str) -> TokenPairFuture<'a> {
        let span = tracing::debug_span!("AppwriteOAuthProvider::exchange_authorization_code");
        Box::pin(
            async move {
                let (tokens, _session) = appwrite::oauth::complete_authorization_code_grant(
                    &self.client,
                    code,
                )
                .await
                .map_err(anyhow::Error::from)?;

                Ok((tokens.access_token.into(), tokens.refresh_token.into()))
            }
            .instrument(span),
        )
    }

    fn refresh_access_token<'a>(&'a self, refresh_token: &'a RefreshToken) -> TokenPairFuture<'a> {
        let span = tracing::debug_span!("AppwriteOAuthProvider::refresh_access_token");
        Box::pin(
            async move {
                let tokens = appwrite::oauth::complete_refresh_token_grant(
                    &self.client,
                    refresh_token.as_str(),
                )
                .await
                .map_err(anyhow::Error::from)?;

                Ok((tokens.access_token.into(), tokens.refresh_token.into()))
            }
            .instrument(span),
        )
    }
}
