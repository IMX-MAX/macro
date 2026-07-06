// S3Client is replaced by MockS3Client in test builds via automock,
// so the real struct and all helper functions appear unused during `cargo test`.
#![cfg_attr(test, allow(dead_code))]

mod copy_document;
mod delete;
mod exists;
mod get;
mod get_folder;
mod internal_presigned_helpers;
mod put_presigned_url;
mod upload_document;

use std::sync::Arc;

use anyhow::Context as _;
use aws_sdk_s3::{self as s3, primitives::ByteStream};
#[allow(unused_imports)]
use mockall::automock;

#[cfg(test)]
pub use MockS3Client as S3;
#[cfg(not(test))]
pub use S3Client as S3;
use tokio::sync::Semaphore;

use model::document::{ContentType, FileType};

#[derive(Clone, Debug)]
pub struct S3Client {
    /// Inner S3 client
    inner: s3::Client,
    document_storage_bucket: String,
    docx_upload_bucket: String,
    upload_staging_bucket: String,
    /// Optional Appwrite Storage backend for the primary document bucket.
    ///
    /// When set, direct blob operations against the document storage bucket
    /// (upload/get/exists/copy/delete/list) are served by an Appwrite bucket
    /// instead of S3. Presigned-URL generation still uses S3, since Appwrite
    /// has no equivalent presigned upload mechanism.
    appwrite: Option<appwrite::storage::AppwriteStorage>,
}

#[cfg_attr(test, automock)]
impl S3Client {
    pub fn new(
        inner: s3::Client,
        document_storage_bucket: &str,
        docx_upload_bucket: &str,
        upload_staging_bucket: &str,
    ) -> Self {
        Self::new_with_appwrite(
            inner,
            document_storage_bucket,
            docx_upload_bucket,
            upload_staging_bucket,
            None,
        )
    }

    /// Like [`S3Client::new`], but optionally routes direct blob operations
    /// against the document storage bucket to an Appwrite Storage bucket.
    ///
    /// When `appwrite` is `Some`, upload/get/exists/copy/delete/list for the
    /// document storage bucket are served by Appwrite instead of S3.
    /// Presigned-URL generation still uses S3, since Appwrite has no
    /// equivalent presigned upload mechanism.
    pub fn new_with_appwrite(
        inner: s3::Client,
        document_storage_bucket: &str,
        docx_upload_bucket: &str,
        upload_staging_bucket: &str,
        appwrite: Option<appwrite::storage::AppwriteStorage>,
    ) -> Self {
        Self {
            inner,
            document_storage_bucket: document_storage_bucket.to_string(),
            docx_upload_bucket: docx_upload_bucket.to_string(),
            upload_staging_bucket: upload_staging_bucket.to_string(),
            appwrite,
        }
    }

    pub fn get_document_storage_bucket(&self) -> &str {
        &self.document_storage_bucket
    }

    pub fn get_docx_upload_bucket(&self) -> &str {
        &self.docx_upload_bucket
    }

    pub async fn get_document(&self, key: &str) -> anyhow::Result<Vec<u8>> {
        if let Some(appwrite) = &self.appwrite {
            return appwrite
                .get(key)
                .await
                .map_err(anyhow::Error::from)
                .with_context(|| format!("could not get item {key} from Appwrite bucket"));
        }
        get::get(&self.inner, &self.document_storage_bucket, key).await
    }

    pub async fn upload_document(&self, key: &str, content: Vec<u8>) -> anyhow::Result<()> {
        if let Some(appwrite) = &self.appwrite {
            let content_type = content_type_from_key(key);
            appwrite
                .put(key, &content, content_type.mime_type())
                .await
                .map_err(anyhow::Error::from)
                .with_context(|| format!("could not upload item {key} to Appwrite bucket"))?;
            return Ok(());
        }
        let stream = ByteStream::from(content);
        upload_document::upload_document(&self.inner, &self.document_storage_bucket, key, stream)
            .await
    }

    pub async fn get_snapshot_presigned_url(&self, key: &str) -> anyhow::Result<String> {
        internal_presigned_helpers::get_presigned_url(
            &self.inner,
            &self.document_storage_bucket,
            key,
        )
        .await
    }

    pub async fn put_snapshot_presigned_url(&self, key: &str) -> anyhow::Result<String> {
        internal_presigned_helpers::put_internal_presigned_url(
            &self.inner,
            &self.document_storage_bucket,
            key,
        )
        .await
    }

    pub async fn put_document_storage_presigned_url(
        &self,
        key: &str,
        sha: &str,
        content_type: ContentType,
    ) -> anyhow::Result<String> {
        put_presigned_url::put_presigned_url(
            &self.inner,
            &self.document_storage_bucket,
            key,
            sha,
            content_type,
        )
        .await
    }

    /// Generates a presigned url for uploading a docx document
    pub async fn put_docx_upload_presigned_url(
        &self,
        key: &str,
        sha: &str,
        content_type: ContentType,
    ) -> anyhow::Result<String> {
        put_presigned_url::put_presigned_url(
            &self.inner,
            &self.docx_upload_bucket,
            key,
            sha,
            content_type,
        )
        .await
    }

    /// Generates a presigned url for uploading a file to the staging bucket
    pub async fn put_upload_zip_staging_presigned_url(
        &self,
        key: &str,
        sha: &str,
    ) -> anyhow::Result<String> {
        put_presigned_url::put_presigned_url(
            &self.inner,
            &self.upload_staging_bucket,
            key,
            sha,
            FileType::Zip.into(),
        )
        .await
    }

    pub async fn copy_document(
        &self,
        source_key: &str,
        destination_key: &str,
    ) -> anyhow::Result<()> {
        if let Some(appwrite) = &self.appwrite {
            return appwrite
                .copy(source_key, destination_key)
                .await
                .map_err(anyhow::Error::from)
                .with_context(|| {
                    format!("could not copy {source_key} to {destination_key} in Appwrite bucket")
                });
        }
        copy_document::copy_document(
            &self.inner,
            &self.document_storage_bucket,
            source_key,
            destination_key,
        )
        .await
    }

    /// Deletes all document instances stored under a user's document
    pub async fn delete_document(&self, user_id: &str, document_id: &str) -> anyhow::Result<()> {
        if let Some(appwrite) = &self.appwrite {
            let prefix = format!("{user_id}/{document_id}");
            return appwrite
                .delete_prefix(&prefix)
                .await
                .map_err(anyhow::Error::from)
                .with_context(|| {
                    format!("could not delete prefix {prefix} from Appwrite bucket")
                });
        }
        delete::delete_document(
            &self.inner,
            &self.document_storage_bucket,
            user_id,
            document_id,
        )
        .await
    }

    pub async fn exists(&self, key: &str) -> anyhow::Result<bool> {
        if let Some(appwrite) = &self.appwrite {
            return appwrite
                .exists(key)
                .await
                .map_err(anyhow::Error::from)
                .with_context(|| format!("could not check existence of {key} in Appwrite bucket"));
        }
        exists::exists(&self.inner, &self.document_storage_bucket, key).await
    }

    /// Gets all the keys in a folder
    /// Returns a list of the (file_name, file_type) for each file in the folder
    #[tracing::instrument(skip(self))]
    pub async fn get_folder_content_names(
        &self,
        folder_path: &str,
    ) -> anyhow::Result<Vec<(String, String)>> {
        if let Some(appwrite) = &self.appwrite {
            let normalized = if folder_path.ends_with('/') {
                folder_path.to_string()
            } else {
                format!("{folder_path}/")
            };
            let keys = appwrite
                .list_prefix(&normalized)
                .await
                .map_err(anyhow::Error::from)
                .with_context(|| {
                    format!("could not list folder {normalized} in Appwrite bucket")
                })?;
            return Ok(keys
                .into_iter()
                .filter(|key| key.starts_with(&normalized) && key != &normalized)
                .map(|key| {
                    let filename = key[normalized.len()..].to_string();
                    let parts: Vec<&str> = filename.split('.').collect();
                    if parts.len() > 1 {
                        (parts[0].to_string(), parts.last().unwrap().to_string())
                    } else {
                        (filename, String::new())
                    }
                })
                .collect());
        }
        get_folder::get_folder_content_names(
            &self.inner,
            &self.document_storage_bucket,
            folder_path,
        )
        .await
    }

    pub async fn shas_exist(&self, shas: &Vec<String>) -> anyhow::Result<bool> {
        if shas.is_empty() {
            return Ok(true);
        }
        let semaphore = Arc::new(Semaphore::new(10));

        let mut futures = vec![];
        for sha in shas {
            let semaphore = semaphore.clone(); // Clone the semaphore for each iteration
            let this = self.clone();
            let shared_sha = sha.clone();

            // Create an async block that acquires a permit before spawning the task
            let future = async move {
                let permit = semaphore.acquire_owned().await.unwrap(); // Acquire the semaphore permit
                let result = this.exists(shared_sha.as_str()).await;
                drop(permit); // Release the permit after task completes
                (shared_sha.clone(), result)
            };
            futures.push(future);
        }

        let results = futures::future::join_all(futures).await;
        for (sha, result) in results {
            match result {
                Ok(exists) => {
                    if !exists {
                        tracing::error!(sha=?sha, "missing sha");
                        return Ok(false);
                    }
                }
                Err(e) => {
                    tracing::error!(error=?e, "unable to verify sha exists");
                    return Err(e);
                }
            }
        }
        Ok(true)
    }
}

/// Best-effort content-type detection from a storage key's file extension.
///
/// Falls back to `application/octet-stream` when the key has no recognizable
/// extension. Only used by the Appwrite backend, which — unlike S3 presigned
/// uploads — sets the content type at upload time.
fn content_type_from_key(key: &str) -> ContentType {
    key.rsplit('.')
        .next()
        .and_then(|ext| ext.parse::<FileType>().ok())
        .map(ContentType::from)
        .unwrap_or(ContentType::Default)
}
