//! OAuth2 authorization code grant via Appwrite.
//!
//! Provides the OAuth flow that replaces FusionAuth's OAuth with Appwrite's
//! built-in OAuth2 support for Google.

use anyhow::Context;
use crate::AppwriteClient;
use crate::error::AppwriteClientError;
use crate::jwt::{AppwriteSession, TokenPair};

/// Constructs the OAuth2 authorize URL for Google via Appwrite.
#[tracing::instrument(skip(client), err)]
pub fn construct_authorize_url(
    client: &AppwriteClient,
    state: &str,
) -> anyhow::Result<String> {
    client.construct_oauth2_authorize_url::<String>(
        client.oauth_redirect_uri(),
        client.oauth_redirect_uri(),
        Some(state.to_string()),
    )
}

/// Completes the authorization code grant by validating the Appwrite session.
#[tracing::instrument(skip(client), err)]
pub async fn complete_authorization_code_grant(
    client: &AppwriteClient,
    session_id: &str,
) -> Result<(TokenPair, AppwriteSession), AppwriteClientError> {
    let session = crate::jwt::complete_oauth2_session(client, session_id).await?;

    let tokens = TokenPair {
        access_token: session.access_token.clone(),
        refresh_token: session.refresh_token.clone(),
    };

    Ok((tokens, session))
}

/// Refreshes tokens using the Appwrite session refresh endpoint.
#[tracing::instrument(skip(client), err)]
pub async fn complete_refresh_token_grant(
    client: &AppwriteClient,
    session_id: &str,
) -> Result<TokenPair, AppwriteClientError> {
    crate::jwt::refresh_session(client, session_id).await
}
