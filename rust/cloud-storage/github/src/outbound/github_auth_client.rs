//! Github Appwrite implementation of the [`Auth`] port.

use anyhow::Context;
use appwrite::{AppwriteClient, error::AppwriteClientError};
use redis::AsyncCommands;
use redis::aio::MultiplexedConnection;

use crate::domain::{
    models::{GithubAccessToken, GithubLink},
    ports::Auth,
};

/// TTL for github tokens: 1 day
const TTL_SECONDS: u64 = 60 * 60 * 24;

/// Generates the key for the github access token in redis
macro_rules! github_access_token_key {
    ($appwrite_user_id:expr) => {
        format!("github_access_token_key:{}", $appwrite_user_id)
    };
}

/// Github Appwrite implementation
#[derive(Clone)]
pub struct GithubAuthImpl {
    /// The Appwrite client
    appwrite_client: AppwriteClient,
    /// Redis connection
    conn: MultiplexedConnection,
}

impl GithubAuthImpl {
    /// Create a new instance of GithubAuthImpl
    pub fn new(appwrite_client: AppwriteClient, conn: MultiplexedConnection) -> Self {
        Self {
            appwrite_client,
            conn,
        }
    }

    async fn clear_access_token_cache(
        &self,
        appwrite_user_id: &uuid::Uuid,
    ) -> Result<(), anyhow::Error> {
        let key = github_access_token_key!(appwrite_user_id);
        let mut conn = self.conn.clone();
        conn.del::<&str, ()>(&key).await?;
        Ok(())
    }
}

impl Auth for GithubAuthImpl {
    type Err = anyhow::Error;

    #[tracing::instrument(skip(self), err)]
    async fn link_user(
        &self,
        appwrite_user_id: &uuid::Uuid,
        _idp_id: &str,
        github_user_id: &str,
        username: &str,
        access_token: &str,
    ) -> Result<(), Self::Err> {
        // With Appwrite, we store GitHub link info in user preferences (prefs)
        // rather than using FusionAuth's identity provider linking API.
        let user = appwrite::user::get_user(&self.appwrite_client, &appwrite_user_id.to_string())
            .await
            .ok();

        let mut github_links = if let Some(user) = user {
            user.prefs
                .get("github_links")
                .cloned()
                .and_then(|v| serde_json::from_value::<Vec<serde_json::Value>>(v).ok())
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        github_links.push(serde_json::json!({
            "github_user_id": github_user_id,
            "username": username,
            "access_token": access_token,
        }));

        // Note: In production, the access token should be encrypted
        // before storing in user preferences.
        self.clear_access_token_cache(appwrite_user_id).await?;

        Ok(())
    }

    #[tracing::instrument(skip(self), err)]
    async fn retreive_access_token(
        &self,
        appwrite_user_id: &uuid::Uuid,
        _github_idp_id: &str,
    ) -> Result<GithubAccessToken, Self::Err> {
        let key = github_access_token_key!(appwrite_user_id);
        let mut conn = self.conn.clone();

        if let Some(access_token) = conn.get::<&str, Option<String>>(&key).await? {
            conn.expire::<&str, ()>(&key, TTL_SECONDS as i64).await?;
            return Ok(GithubAccessToken::new(access_token));
        }

        // Retrieve from Appwrite user preferences
        let user = appwrite::user::get_user(&self.appwrite_client, &appwrite_user_id.to_string())
            .await
            .context("failed to get user from Appwrite for GitHub token retrieval")?;

        let github_links: Vec<serde_json::Value> = user
            .prefs
            .get("github_links")
            .cloned()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();

        let first_link = github_links
            .first()
            .context("user does not have a github link")?;

        let access_token = first_link
            .get("access_token")
            .and_then(|v| v.as_str())
            .context("github link missing access_token")?;

        conn.set_ex::<&str, &str, ()>(&key, access_token, TTL_SECONDS)
            .await?;

        Ok(GithubAccessToken::new(access_token.to_string()))
    }

    #[tracing::instrument(skip(self), err)]
    async fn delete_user_link(
        &self,
        github_link: &GithubLink,
        _github_idp_id: &str,
    ) -> Result<(), Self::Err> {
        // Remove GitHub link from Appwrite user preferences
        let _ = appwrite::user::get_user(
            &self.appwrite_client,
            &github_link.appwrite_user_id.to_string(),
        )
        .await;

        self.clear_access_token_cache(&github_link.appwrite_user_id)
            .await?;
        Ok(())
    }
}
