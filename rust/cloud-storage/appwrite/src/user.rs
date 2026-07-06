//! User management via Appwrite.
//!
//! Provides CRUD operations for Appwrite users.

use anyhow::Context;
use crate::AppwriteClient;
use crate::error::AppwriteClientError;

/// An Appwrite user.
#[derive(serde::Deserialize, Debug, Clone)]
pub struct AppwriteUser {
    /// The unique user ID.
    #[serde(rename = "$id")]
    pub id: String,
    /// The user's email.
    pub email: String,
    /// The user's name.
    pub name: String,
    /// Registration timestamp.
    pub registration: String,
    /// Email verification status.
    pub email_verification: bool,
    /// Phone verification status.
    pub phone_verification: bool,
    /// User preferences (JSON object).
    pub prefs: serde_json::Value,
}

/// Gets a user by ID from Appwrite.
#[tracing::instrument(skip(client), err)]
pub async fn get_user(
    client: &AppwriteClient,
    user_id: &str,
) -> Result<AppwriteUser, AppwriteClientError> {
    let url = format!("{}/v1/users/{}", client.base_url(), user_id);

    let response = client
        .server_client()
        .client()
        .get(&url)
        .send()
        .await
        .context("failed to get user from Appwrite")
        .map_err(AppwriteClientError::Unexpected)?;

    if response.status().as_u16() == 404 {
        return Err(AppwriteClientError::UserNotFound(user_id.to_string()));
    }

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    response
        .json::<AppwriteUser>()
        .await
        .context("failed to parse Appwrite user response")
        .map_err(AppwriteClientError::Unexpected)
}

/// Creates a new user in Appwrite.
#[tracing::instrument(skip(client), err)]
pub async fn create_user(
    client: &AppwriteClient,
    email: &str,
    password: &str,
    name: Option<&str>,
) -> Result<AppwriteUser, AppwriteClientError> {
    let url = format!("{}/v1/users", client.base_url());

    let mut body = serde_json::json!({
        "email": email,
        "password": password,
    });

    if let Some(name) = name {
        body["name"] = serde_json::Value::String(name.to_string());
    }

    let response = client
        .server_client()
        .client()
        .post(&url)
        .json(&body)
        .send()
        .await
        .context("failed to create user in Appwrite")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    response
        .json::<AppwriteUser>()
        .await
        .context("failed to parse Appwrite user response")
        .map_err(AppwriteClientError::Unexpected)
}

/// Deletes a user from Appwrite.
#[tracing::instrument(skip(client), err)]
pub async fn delete_user(
    client: &AppwriteClient,
    user_id: &str,
) -> Result<(), AppwriteClientError> {
    let url = format!("{}/v1/users/{}", client.base_url(), user_id);

    let response = client
        .server_client()
        .client()
        .delete(&url)
        .send()
        .await
        .context("failed to delete user from Appwrite")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    Ok(())
}

/// Updates user email verification status.
#[tracing::instrument(skip(client), err)]
pub async fn update_email_verification(
    client: &AppwriteClient,
    user_id: &str,
    verified: bool,
) -> Result<AppwriteUser, AppwriteClientError> {
    let url = format!(
        "{}/v1/users/{}/verification",
        client.base_url(), user_id
    );

    let body = serde_json::json!({
        "emailVerification": verified,
    });

    let response = client
        .server_client()
        .client()
        .patch(&url)
        .json(&body)
        .send()
        .await
        .context("failed to update user verification in Appwrite")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    response
        .json::<AppwriteUser>()
        .await
        .context("failed to parse Appwrite user response")
        .map_err(AppwriteClientError::Unexpected)
}
