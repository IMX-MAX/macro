//! JWT session operations for Appwrite.
//!
//! Appwrite issues JWTs for authenticated sessions. This module handles
//! creating sessions, validating tokens, and refreshing them.

use anyhow::Context;
use crate::AppwriteClient;
use crate::error::AppwriteClientError;

/// Response from creating an OAuth2 session via Appwrite.
#[derive(serde::Deserialize, Debug, Clone)]
pub struct AppwriteSession {
    /// The unique session ID.
    #[serde(rename = "$id")]
    pub id: String,
    /// The user ID.
    pub user_id: String,
    /// The session secret (used for some operations).
    pub secret: String,
    /// The JWT access token.
    pub access_token: String,
    /// The refresh token.
    pub refresh_token: String,
    /// Expiration timestamp.
    pub expire: String,
}

/// Response from a token exchange.
#[derive(serde::Deserialize, Debug, Clone)]
pub struct TokenPair {
    /// The access token (JWT).
    pub access_token: String,
    /// The refresh token.
    pub refresh_token: String,
}

/// Completes the OAuth2 authorization code grant via Appwrite.
///
/// After the user consents on Google, Appwrite redirects back with a session.
/// The frontend sends the session to the backend, which validates it.
#[tracing::instrument(skip(client), err)]
pub async fn complete_oauth2_session(
    client: &AppwriteClient,
    session_id: &str,
) -> Result<AppwriteSession, AppwriteClientError> {
    let url = format!("{}/v1/account/sessions/{}", client.base_url(), session_id);

    let response = client
        .server_client()
        .client()
        .get(&url)
        .header("X-Appwrite-Key", &client.api_key)
        .header("X-Appwrite-Project", client.project_id())
        .send()
        .await
        .context("failed to get OAuth2 session from Appwrite")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    response
        .json::<AppwriteSession>()
        .await
        .context("failed to parse Appwrite session response")
        .map_err(AppwriteClientError::Unexpected)
}

/// Refreshes an Appwrite session token.
#[tracing::instrument(skip(client), err)]
pub async fn refresh_session(
    client: &AppwriteClient,
    session_id: &str,
) -> Result<TokenPair, AppwriteClientError> {
    let url = format!(
        "{}/v1/account/sessions/{}/token",
        client.base_url(), session_id
    );

    let response = client
        .server_client()
        .client()
        .post(&url)
        .header("X-Appwrite-Key", &client.api_key)
        .header("X-Appwrite-Project", client.project_id())
        .send()
        .await
        .context("failed to refresh Appwrite session")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    #[derive(serde::Deserialize)]
    struct RefreshResponse {
        #[serde(rename = "$id")]
        id: String,
        access_token: String,
        refresh_token: String,
    }

    let resp: RefreshResponse = response
        .json()
        .await
        .context("failed to parse Appwrite refresh response")
        .map_err(AppwriteClientError::Unexpected)?;

    Ok(TokenPair {
        access_token: resp.access_token,
        refresh_token: resp.refresh_token,
    })
}

/// Deletes an Appwrite session (logout).
#[tracing::instrument(skip(client), err)]
pub async fn delete_session(
    client: &AppwriteClient,
    session_id: &str,
) -> Result<(), AppwriteClientError> {
    let url = format!(
        "{}/v1/account/sessions/{}",
        client.base_url(), session_id
    );

    let response = client
        .server_client()
        .client()
        .delete(&url)
        .header("X-Appwrite-Key", &client.api_key)
        .header("X-Appwrite-Project", client.project_id())
        .send()
        .await
        .context("failed to delete Appwrite session")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    Ok(())
}
