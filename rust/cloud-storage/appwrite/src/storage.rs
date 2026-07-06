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

/// A page of files returned by [`list_files`].
#[derive(serde::Deserialize, Debug, Clone)]
pub struct FileList {
    /// Total number of files matching the query.
    pub total: u64,
    /// The files in this page.
    pub files: Vec<AppwriteFile>,
}

/// Lists files in a bucket, applying the given Appwrite query strings.
///
/// Query strings follow Appwrite's query DSL, e.g.
/// `startsWith("name", "foo/")`, `limit(100)`, `offset(100)`.
#[tracing::instrument(skip(client), err)]
pub async fn list_files(
    client: &AppwriteClient,
    bucket_id: &str,
    queries: &[String],
) -> Result<FileList, AppwriteClientError> {
    let url = format!("{}/v1/storage/buckets/{}/files", client.base_url(), bucket_id);

    let mut request = client.server_client().client().get(&url);
    if !queries.is_empty() {
        request = request.query(&queries.iter().map(|q| ("queries[]", q)).collect::<Vec<_>>());
    }

    let response = request
        .send()
        .await
        .context("failed to list files from Appwrite Storage")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    response
        .json::<FileList>()
        .await
        .context("failed to parse Appwrite file list response")
        .map_err(AppwriteClientError::Unexpected)
}

/// A blob store backed by a single Appwrite Storage bucket.
///
/// [`AppwriteStorage`] presents an S3-like, key-addressed interface on top of
/// Appwrite Storage so that services which previously stored blobs in an S3
/// bucket can store them in an Appwrite bucket instead.
///
/// ## Key mapping
///
/// Appwrite file IDs are limited to 36 characters and a restricted alphabet,
/// so arbitrary storage keys (which look like `user_id/document_id/version`)
/// cannot be used directly. Instead the original key is:
///
/// - stored verbatim as the Appwrite file **name** (used for prefix queries), and
/// - hashed into a deterministic, valid file **ID** via [`AppwriteStorage::file_id`].
///
/// This keeps `get`/`put`/`delete` O(1) by key while still supporting
/// prefix-based listing and deletion via name queries.
#[derive(Clone, Debug)]
pub struct AppwriteStorage {
    client: AppwriteClient,
    bucket_id: String,
}

impl AppwriteStorage {
    /// Creates a new bucket-bound storage handle.
    pub fn new(client: AppwriteClient, bucket_id: impl Into<String>) -> Self {
        Self {
            client,
            bucket_id: bucket_id.into(),
        }
    }

    /// Returns the bucket ID this handle is bound to.
    pub fn bucket_id(&self) -> &str {
        &self.bucket_id
    }

    /// Maps an arbitrary storage key to a deterministic, valid Appwrite file ID.
    ///
    /// Uses the first 32 hex characters (128 bits) of the SHA-256 of the key.
    /// Collisions are astronomically unlikely, and the result only ever
    /// contains `[0-9a-f]`, which satisfies Appwrite's file-ID constraints
    /// (max 36 chars, must not start with a special character).
    pub fn file_id(key: &str) -> String {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(key.as_bytes());
        hex::encode(digest)[..32].to_string()
    }

    /// Uploads (or overwrites) the blob stored at `key`.
    ///
    /// Appwrite rejects creating a file whose ID already exists, so any
    /// existing object at this key is deleted first to give S3-like
    /// overwrite semantics.
    #[tracing::instrument(skip(self, content), err)]
    pub async fn put(
        &self,
        key: &str,
        content: &[u8],
        content_type: &str,
    ) -> Result<AppwriteFile, AppwriteClientError> {
        let file_id = Self::file_id(key);
        // Best-effort delete so re-uploads to the same key succeed.
        self.delete(key).await?;
        create_file(
            &self.client,
            &self.bucket_id,
            &file_id,
            key,
            content,
            content_type,
        )
        .await
    }

    /// Downloads the blob stored at `key`.
    #[tracing::instrument(skip(self), err)]
    pub async fn get(&self, key: &str) -> Result<Vec<u8>, AppwriteClientError> {
        download_file(&self.client, &self.bucket_id, &Self::file_id(key)).await
    }

    /// Returns whether a blob exists at `key`.
    #[tracing::instrument(skip(self), err)]
    pub async fn exists(&self, key: &str) -> Result<bool, AppwriteClientError> {
        match get_file(&self.client, &self.bucket_id, &Self::file_id(key)).await {
            Ok(_) => Ok(true),
            Err(AppwriteClientError::ApiError { status: 404, .. }) => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// Deletes the blob stored at `key`. Missing objects are treated as success.
    #[tracing::instrument(skip(self), err)]
    pub async fn delete(&self, key: &str) -> Result<(), AppwriteClientError> {
        match delete_file(&self.client, &self.bucket_id, &Self::file_id(key)).await {
            Ok(()) => Ok(()),
            Err(AppwriteClientError::ApiError { status: 404, .. }) => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// Copies the blob at `source_key` to `destination_key`.
    ///
    /// Appwrite has no server-side copy, so the bytes are downloaded and
    /// re-uploaded.
    #[tracing::instrument(skip(self), err)]
    pub async fn copy(
        &self,
        source_key: &str,
        destination_key: &str,
    ) -> Result<(), AppwriteClientError> {
        let file = get_file(&self.client, &self.bucket_id, &Self::file_id(source_key)).await?;
        let bytes = self.get(source_key).await?;
        self.put(destination_key, &bytes, &file.mime_type).await?;
        Ok(())
    }

    /// Lists every key stored under the given `prefix`, paging through results.
    #[tracing::instrument(skip(self), err)]
    pub async fn list_prefix(&self, prefix: &str) -> Result<Vec<String>, AppwriteClientError> {
        const PAGE_SIZE: u64 = 100;
        let mut offset = 0u64;
        let mut keys = Vec::new();

        loop {
            let queries = vec![
                format!("startsWith(\"name\", \"{}\")", escape_query_value(prefix)),
                format!("limit({})", PAGE_SIZE),
                format!("offset({})", offset),
            ];
            let page = list_files(&self.client, &self.bucket_id, &queries).await?;
            let count = page.files.len() as u64;
            keys.extend(page.files.into_iter().map(|f| f.name));

            if count < PAGE_SIZE {
                break;
            }
            offset += PAGE_SIZE;
        }

        Ok(keys)
    }

    /// Deletes every blob stored under the given `prefix`.
    #[tracing::instrument(skip(self), err)]
    pub async fn delete_prefix(&self, prefix: &str) -> Result<(), AppwriteClientError> {
        for key in self.list_prefix(prefix).await? {
            self.delete(&key).await?;
        }
        Ok(())
    }

    /// Returns a view URL for the blob stored at `key`.
    pub fn view_url(&self, key: &str) -> String {
        get_file_view_url(&self.client, &self.bucket_id, &Self::file_id(key))
    }
}

/// Escapes a value for safe inclusion in an Appwrite query string literal.
fn escape_query_value(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}
