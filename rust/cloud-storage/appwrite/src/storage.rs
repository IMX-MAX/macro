//! Storage operations via Appwrite.
//!
//! Provides file upload, download, and management operations via Appwrite
//! Storage, replacing S3 for file storage.

use anyhow::Context;
use crate::AppwriteClient;
use crate::error::AppwriteClientError;

/// An Appwrite storage bucket.
#[derive(serde::Deserialize, Debug, Clone)]
pub struct AppwriteBucket {
    /// The unique bucket ID.
    #[serde(rename = "$id")]
    pub id: String,
    /// The bucket name.
    pub name: String,
    /// Maximum file size allowed.
    pub maximum_file_size: u64,
    /// Allowed file extensions.
    pub allowed_file_extensions: Vec<String>,
}

/// An Appwrite file.
#[derive(serde::Deserialize, Debug, Clone)]
pub struct AppwriteFile {
    /// The unique file ID.
    #[serde(rename = "$id")]
    pub id: String,
    /// The bucket ID.
    #[serde(rename = "$bucketId")]
    pub bucket_id: String,
    /// The file name.
    pub name: String,
    /// Creation timestamp.
    #[serde(rename = "$createdAt")]
    pub created_at: String,
    /// Update timestamp.
    #[serde(rename = "$updatedAt")]
    pub updated_at: String,
    /// File signature.
    pub signature: String,
    /// MIME type.
    pub mime_type: String,
    /// File size in bytes.
    pub size_original: u64,
}

/// Creates a file in Appwrite Storage.
#[tracing::instrument(skip(client, file_data), err)]
pub async fn create_file(
    client: &AppwriteClient,
    bucket_id: &str,
    file_id: &str,
    file_name: &str,
    file_data: &[u8],
    content_type: &str,
) -> Result<AppwriteFile, AppwriteClientError> {
    let url = format!(
        "{}/v1/storage/buckets/{}/files",
        client.base_url(), bucket_id
    );

    let form = reqwest::multipart::Form::new()
        .text("fileId", file_id.to_string())
        .part(
            "file",
            reqwest::multipart::Part::bytes(file_data.to_vec())
                .file_name(file_name.to_string())
                .mime_str(content_type)
                .unwrap_or_else(|_| reqwest::multipart::Part::bytes(file_data.to_vec())
                    .file_name(file_name.to_string())),
        );

    let response = client
        .server_client()
        .client()
        .post(&url)
        .multipart(form)
        .send()
        .await
        .context("failed to create file in Appwrite Storage")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    response
        .json::<AppwriteFile>()
        .await
        .context("failed to parse Appwrite file response")
        .map_err(AppwriteClientError::Unexpected)
}

/// Gets a file by ID.
#[tracing::instrument(skip(client), err)]
pub async fn get_file(
    client: &AppwriteClient,
    bucket_id: &str,
    file_id: &str,
) -> Result<AppwriteFile, AppwriteClientError> {
    let url = format!(
        "{}/v1/storage/buckets/{}/files/{}",
        client.base_url(), bucket_id, file_id
    );

    let response = client
        .server_client()
        .client()
        .get(&url)
        .send()
        .await
        .context("failed to get file from Appwrite Storage")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    response
        .json::<AppwriteFile>()
        .await
        .context("failed to parse Appwrite file response")
        .map_err(AppwriteClientError::Unexpected)
}

/// Downloads a file by ID.
#[tracing::instrument(skip(client), err)]
pub async fn download_file(
    client: &AppwriteClient,
    bucket_id: &str,
    file_id: &str,
) -> Result<Vec<u8>, AppwriteClientError> {
    let url = format!(
        "{}/v1/storage/buckets/{}/files/{}/download",
        client.base_url(), bucket_id, file_id
    );

    let response = client
        .server_client()
        .client()
        .get(&url)
        .send()
        .await
        .context("failed to download file from Appwrite Storage")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    let bytes = response
        .bytes()
        .await
        .context("failed to read file bytes from Appwrite")
        .map_err(AppwriteClientError::Unexpected)?;

    Ok(bytes.to_vec())
}

/// Deletes a file from Appwrite Storage.
#[tracing::instrument(skip(client), err)]
pub async fn delete_file(
    client: &AppwriteClient,
    bucket_id: &str,
    file_id: &str,
) -> Result<(), AppwriteClientError> {
    let url = format!(
        "{}/v1/storage/buckets/{}/files/{}",
        client.base_url(), bucket_id, file_id
    );

    let response = client
        .server_client()
        .client()
        .delete(&url)
        .send()
        .await
        .context("failed to delete file from Appwrite Storage")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    Ok(())
}

/// Gets a file view URL (for public or authenticated access).
pub fn get_file_view_url(
    client: &AppwriteClient,
    bucket_id: &str,
    file_id: &str,
) -> String {
    format!(
        "{}/v1/storage/buckets/{}/files/{}/view?project={}",
        client.base_url(), bucket_id, file_id, client.project_id()
    )
}
