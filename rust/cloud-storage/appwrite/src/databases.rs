//! Database operations via Appwrite.
//!
//! Provides CRUD operations for Appwrite Databases, replacing direct
//! PostgreSQL access for services that migrate to Appwrite.

use anyhow::Context;
use crate::AppwriteClient;
use crate::error::AppwriteClientError;

/// An Appwrite database.
#[derive(serde::Deserialize, Debug, Clone)]
pub struct AppwriteDatabase {
    /// The unique database ID.
    #[serde(rename = "$id")]
    pub id: String,
    /// The database name.
    pub name: String,
}

/// An Appwrite collection.
#[derive(serde::Deserialize, Debug, Clone)]
pub struct AppwriteCollection {
    /// The unique collection ID.
    #[serde(rename = "$id")]
    pub id: String,
    /// The collection name.
    pub name: String,
}

/// An Appwrite document.
#[derive(serde::Deserialize, Debug, Clone)]
pub struct AppwriteDocument {
    /// The unique document ID.
    #[serde(rename = "$id")]
    pub id: String,
    /// The collection ID.
    #[serde(rename = "$collectionId")]
    pub collection_id: String,
    /// The database ID.
    #[serde(rename = "$databaseId")]
    pub database_id: String,
    /// Creation timestamp.
    #[serde(rename = "$createdAt")]
    pub created_at: String,
    /// Update timestamp.
    #[serde(rename = "$updatedAt")]
    pub updated_at: String,
    /// Document permissions.
    #[serde(rename = "$permissions")]
    pub permissions: serde_json::Value,
    /// The document data fields.
    #[serde(flatten)]
    pub data: serde_json::Value,
}

/// Document list response.
#[derive(serde::Deserialize, Debug, Clone)]
pub struct DocumentList {
    /// Total number of documents.
    pub total: u64,
    /// The list of documents.
    pub documents: Vec<AppwriteDocument>,
}

/// Creates a document in an Appwrite collection.
#[tracing::instrument(skip(client, data), err)]
pub async fn create_document(
    client: &AppwriteClient,
    database_id: &str,
    collection_id: &str,
    document_id: &str,
    data: &serde_json::Value,
) -> Result<AppwriteDocument, AppwriteClientError> {
    let url = format!(
        "{}/v1/databases/{}/collections/{}/documents",
        client.base_url(), database_id, collection_id
    );

    let body = serde_json::json!({
        "documentId": document_id,
        "data": data,
    });

    let response = client
        .server_client()
        .client()
        .post(&url)
        .json(&body)
        .send()
        .await
        .context("failed to create document in Appwrite")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    response
        .json::<AppwriteDocument>()
        .await
        .context("failed to parse Appwrite document response")
        .map_err(AppwriteClientError::Unexpected)
}

/// Gets a document by ID.
#[tracing::instrument(skip(client), err)]
pub async fn get_document(
    client: &AppwriteClient,
    database_id: &str,
    collection_id: &str,
    document_id: &str,
) -> Result<AppwriteDocument, AppwriteClientError> {
    let url = format!(
        "{}/v1/databases/{}/collections/{}/documents/{}",
        client.base_url(), database_id, collection_id, document_id
    );

    let response = client
        .server_client()
        .client()
        .get(&url)
        .send()
        .await
        .context("failed to get document from Appwrite")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    response
        .json::<AppwriteDocument>()
        .await
        .context("failed to parse Appwrite document response")
        .map_err(AppwriteClientError::Unexpected)
}

/// Updates a document.
#[tracing::instrument(skip(client, data), err)]
pub async fn update_document(
    client: &AppwriteClient,
    database_id: &str,
    collection_id: &str,
    document_id: &str,
    data: &serde_json::Value,
) -> Result<AppwriteDocument, AppwriteClientError> {
    let url = format!(
        "{}/v1/databases/{}/collections/{}/documents/{}",
        client.base_url(), database_id, collection_id, document_id
    );

    let body = serde_json::json!({
        "data": data,
    });

    let response = client
        .server_client()
        .client()
        .patch(&url)
        .json(&body)
        .send()
        .await
        .context("failed to update document in Appwrite")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    response
        .json::<AppwriteDocument>()
        .await
        .context("failed to parse Appwrite document response")
        .map_err(AppwriteClientError::Unexpected)
}

/// Deletes a document.
#[tracing::instrument(skip(client), err)]
pub async fn delete_document(
    client: &AppwriteClient,
    database_id: &str,
    collection_id: &str,
    document_id: &str,
) -> Result<(), AppwriteClientError> {
    let url = format!(
        "{}/v1/databases/{}/collections/{}/documents/{}",
        client.base_url(), database_id, collection_id, document_id
    );

    let response = client
        .server_client()
        .client()
        .delete(&url)
        .send()
        .await
        .context("failed to delete document from Appwrite")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    Ok(())
}

/// Lists documents in a collection with optional queries.
#[tracing::instrument(skip(client), err)]
pub async fn list_documents(
    client: &AppwriteClient,
    database_id: &str,
    collection_id: &str,
    queries: &[String],
) -> Result<DocumentList, AppwriteClientError> {
    let url = format!(
        "{}/v1/databases/{}/collections/{}/documents",
        client.base_url(), database_id, collection_id
    );

    let mut request = client.server_client().client().get(&url);

    if !queries.is_empty() {
        request = request.query(&queries.iter().map(|q| ("queries[]", q)).collect::<Vec<_>>());
    }

    let response = request
        .send()
        .await
        .context("failed to list documents from Appwrite")
        .map_err(AppwriteClientError::Unexpected)?;

    if !response.status().is_success() {
        return Err(AppwriteClientError::from_response(response).await);
    }

    response
        .json::<DocumentList>()
        .await
        .context("failed to parse Appwrite document list response")
        .map_err(AppwriteClientError::Unexpected)
}
