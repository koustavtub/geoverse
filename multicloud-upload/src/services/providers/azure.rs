use crate::models::{ProviderConfig, ProviderResult};
use crate::services::providers::{make_result, CloudProvider};
use async_trait::async_trait;
use azure_storage::prelude::*;
use azure_storage_blobs::prelude::*;
use bytes::Bytes;
use std::time::Instant;

pub struct AzureProvider {
    client: ContainerClient,
    bucket: String, // container name
    role: String,
}

impl AzureProvider {
    pub fn from_creds(cfg: &ProviderConfig, creds: serde_json::Value) -> Self {
        let account = creds["account_name"].as_str().unwrap_or("").to_owned();
        let key = creds["account_key"].as_str().unwrap_or("").to_owned();
        let storage_creds = StorageCredentials::access_key(account.clone(), key);
        let container_client = ClientBuilder::new(account, storage_creds)
            .container_client(&cfg.bucket);

        Self {
            client: container_client,
            bucket: cfg.bucket.clone(),
            role: cfg.role.clone(),
        }
    }
}

#[async_trait]
impl CloudProvider for AzureProvider {
    fn name(&self) -> &str {
        "azure"
    }

    async fn upload(
        &self,
        object_key: &str,
        content_type: &str,
        data: Bytes,
        attempt: u32,
    ) -> ProviderResult {
        let start = Instant::now();
        let blob_client = self.client.blob_client(object_key);
        let ct = content_type.to_owned(); // own it so it outlives the builder
        let result = blob_client
            .put_block_blob(data)
            .content_type(ct)
            .await;

        match result {
            Ok(_) => make_result("azure", &self.role, true, None, attempt, start, None),
            Err(e) => make_result(
                "azure",
                &self.role,
                false,
                Some(e.to_string()),
                attempt,
                start,
                None,
            ),
        }
    }

    async fn object_exists(&self, object_key: &str) -> anyhow::Result<bool> {
        let blob_client = self.client.blob_client(object_key);
        match blob_client.get_properties().await {
            Ok(_) => Ok(true),
            Err(e) if e.to_string().contains("BlobNotFound") => Ok(false),
            Err(e) => Err(anyhow::anyhow!(e)),
        }
    }
}
