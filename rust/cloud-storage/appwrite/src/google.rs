//! Google OAuth integration via Appwrite.
//!
//! Appwrite handles the Google OAuth flow server-side. This module provides
//! helpers for constructing OAuth URLs and exchanging codes.

use crate::AppwriteClient;
use crate::error::AppwriteClientError;

/// Google OAuth provider for Appwrite.
pub struct GoogleOAuthProvider<'a> {
    client: &'a AppwriteClient,
}

impl<'a> GoogleOAuthProvider<'a> {
    /// Creates a new Google OAuth provider bound to the Appwrite client.
    pub fn new(client: &'a AppwriteClient) -> Self {
        Self { client }
    }

    /// Constructs the Google OAuth authorize URL via Appwrite.
    ///
    /// The user is redirected to Appwrite's OAuth2 endpoint, which then
    /// redirects to Google for consent. After consent, Appwrite creates
    /// a session and redirects back to the success URL.
    pub fn authorize_url(&self, state: &str) -> Result<String, AppwriteClientError> {
        let success_url = self.client.oauth_redirect_uri();
        let failure_url = self.client.oauth_redirect_uri();

        self.client
            .construct_oauth2_authorize_url::<String>(success_url, failure_url, Some(state.to_string()))
            .map_err(|e| AppwriteClientError::OAuthError(e.to_string()))
    }
}
