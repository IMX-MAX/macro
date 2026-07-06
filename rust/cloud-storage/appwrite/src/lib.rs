#![deny(missing_docs)]
//! Appwrite server API client library.
//!
//! Replaces FusionAuth for authentication and provides Appwrite Databases
//! and Storage access for backend services.

/// Appwrite error types.
pub mod error;
/// Google OAuth integration via Appwrite.
pub mod google;
/// JWT session operations (create, validate, refresh).
pub mod jwt;
/// OAuth2 authorization code grant via Appwrite.
pub mod oauth;
/// User management (create, delete, get, update).
pub mod user;
/// Database operations (collections, documents).
pub mod databases;
/// Storage operations (buckets, files).
pub mod storage;

/// Result type alias using [`error::AppwriteClientError`] as the default error.
pub type Result<T, E = error::AppwriteClientError> = std::result::Result<T, E>;

use reqwest::header::HeaderMap;

const APPWRITE_API_KEY_HEADER: &str = "X-Appwrite-Key";
const APPWRITE_PROJECT_HEADER: &str = "X-Appwrite-Project";

/// An HTTP client authenticated with the Appwrite server API key.
#[derive(Clone, Debug)]
pub struct ServerClient {
    inner: reqwest::Client,
    base_url: String,
}

impl ServerClient {
    /// Creates a new server client with the given API key and project ID.
    pub fn new(base_url: &str, api_key: &str, project_id: &str) -> Self {
        let mut headers = HeaderMap::new();
        headers.insert(APPWRITE_API_KEY_HEADER, api_key.parse().unwrap());
        headers.insert(APPWRITE_PROJECT_HEADER, project_id.parse().unwrap());
        headers.insert(
            reqwest::header::CONTENT_TYPE,
            "application/json".parse().unwrap(),
        );

        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .unwrap();

        Self {
            inner: client,
            base_url: base_url.to_string(),
        }
    }

    /// Returns a reference to the inner reqwest client.
    pub fn client(&self) -> &reqwest::Client {
        &self.inner
    }

    /// Returns the base URL for API calls.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }
}

/// The main Appwrite API client.
#[derive(Clone, Debug)]
pub struct AppwriteClient {
    /// The Appwrite project ID.
    project_id: String,
    /// The Appwrite server API key (full access).
    api_key: String,
    /// The base URL for the Appwrite API.
    base_url: String,
    /// The OAuth redirect URI.
    oauth_redirect_uri: String,
    /// The Google OAuth client ID.
    google_client_id: String,
    /// The Google OAuth client secret.
    google_client_secret: String,
    /// The authenticated server client.
    server_client: ServerClient,
}

impl AppwriteClient {
    /// Creates a new Appwrite client with the given configuration.
    pub fn new(
        project_id: String,
        api_key: String,
        base_url: String,
        oauth_redirect_uri: String,
        google_client_id: String,
        google_client_secret: String,
    ) -> Self {
        let server_client = ServerClient::new(&base_url, &api_key, &project_id);

        Self {
            project_id,
            api_key,
            base_url,
            oauth_redirect_uri,
            google_client_id,
            google_client_secret,
            server_client,
        }
    }

    /// Returns the Google OAuth client ID.
    pub fn google_client_id(&self) -> &str {
        &self.google_client_id
    }

    /// Returns the project ID.
    pub fn project_id(&self) -> &str {
        &self.project_id
    }

    /// Returns the base URL.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Returns the OAuth redirect URI.
    pub fn oauth_redirect_uri(&self) -> &str {
        &self.oauth_redirect_uri
    }

    /// Returns a reference to the server client.
    pub fn server_client(&self) -> &ServerClient {
        &self.server_client
    }

    /// Constructs the OAuth2 authorize URL for Google login via Appwrite.
    ///
    /// Appwrite's OAuth flow redirects the user to Appwrite's endpoint which
    /// then proxies to Google. The success/failure URLs control post-auth routing.
    #[tracing::instrument(skip(self, state), level = tracing::Level::TRACE)]
    pub fn construct_oauth2_authorize_url<T>(
        &self,
        success_url: &str,
        failure_url: &str,
        state: Option<T>,
    ) -> anyhow::Result<String>
    where
        T: serde::Serialize + std::fmt::Debug + 'static,
    {
        let mut url = reqwest::Url::parse(&format!(
            "{}/v1/account/sessions/oauth2/google",
            self.base_url
        ))
        .expect("Invalid base URL");

        url.query_pairs_mut()
            .append_pair("success", success_url)
            .append_pair("failure", failure_url)
            .append_pair("project", &self.project_id);

        if let Some(state) = state {
            tracing::trace!(state=?state, "state provided");
            let state_str = serde_json::to_string(&state)?;
            url.query_pairs_mut()
                .append_pair("state", &state_str);
        }

        Ok(url.to_string())
    }
}
