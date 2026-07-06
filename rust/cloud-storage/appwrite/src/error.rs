//! Appwrite client error types.

use thiserror::Error;

/// Errors returned by the Appwrite client.
#[derive(Error, Debug)]
pub enum AppwriteClientError {
    /// A request to the Appwrite API failed.
    #[error("Appwrite API error: {details}")]
    ApiError {
        /// HTTP status code.
        status: u16,
        /// Error details from the response body.
        details: String,
    },
    /// A JWT validation or creation error.
    #[error("JWT error: {0}")]
    JwtError(String),
    /// An OAuth flow error.
    #[error("OAuth error: {0}")]
    OAuthError(String),
    /// The session has expired.
    #[error("Session expired")]
    SessionExpired,
    /// The user was not found.
    #[error("User not found: {0}")]
    UserNotFound(String),
    /// A database operation failed.
    #[error("Database error: {0}")]
    DatabaseError(String),
    /// A storage operation failed.
    #[error("Storage error: {0}")]
    StorageError(String),
    /// An unexpected error occurred.
    #[error("Unexpected error: {0}")]
    Unexpected(#[from] anyhow::Error),
}

impl AppwriteClientError {
    /// Creates an API error from an HTTP response.
    pub async fn from_response(response: reqwest::Response) -> Self {
        let status = response.status().as_u16();
        let details = response.text().await.unwrap_or_default();
        Self::ApiError { status, details }
    }
}
