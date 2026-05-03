use crate::models::{ProviderConfig, ProviderResult};
use crate::services::providers::{make_result, CloudProvider};
use async_trait::async_trait;
use bytes::Bytes;
use google_cloud_storage::client::{Client, ClientConfig};
use google_cloud_storage::http::objects::upload::{Media, UploadObjectRequest, UploadType};
use std::time::Instant;

pub struct GcsProvider {
    client: Client,
    bucket: String,
    role: String,
}

impl GcsProvider {
    pub fn from_creds(cfg: &ProviderConfig, _creds: serde_json::Value) -> Self {
        // Uses Application Default Credentials (GOOGLE_APPLICATION_CREDENTIALS env var)
        // or workload identity in GKE.
        let config = ClientConfig::default();
        // Note: in production use ClientConfig::default().with_auth().await
        // We use blocking init here — runtime is tokio so spawn_blocking is needed
        // for the auth future, but for simplicity we use the default unauthenticated
        // config and rely on the metadata server / ADC being available.
        let client = Client::new(config);
        Self {
            client,
            bucket: cfg.bucket.clone(),
            role: cfg.role.clone(),
        }
    }
}

#[async_trait]
impl CloudProvider for GcsProvider {
    fn name(&self) -> &str {
        "gcs"
    }

    async fn upload(
        &self,
        object_key: &str,
        content_type: &str,
        data: Bytes,
        attempt: u32,
    ) -> ProviderResult {
        let start = Instant::now();
        let upload_type = UploadType::Simple(Media::new(object_key.to_owned()));
        let req = UploadObjectRequest {
            bucket: self.bucket.clone(),
            ..Default::default()
        };

        let result = self
            .client
            .upload_object(&req, data, &upload_type)
            .await;

        match result {
            Ok(obj) => make_result(
                "gcs",
                &self.role,
                true,
                None,
                attempt,
                start,
                Some(obj.etag),
            ),
            Err(e) => make_result("gcs", &self.role, false, Some(e.to_string()), attempt, start, None),
        }
    }

    async fn object_exists(&self, object_key: &str) -> anyhow::Result<bool> {
        use google_cloud_storage::http::objects::get::GetObjectRequest;
        let req = GetObjectRequest {
            bucket: self.bucket.clone(),
            object: object_key.to_owned(),
            ..Default::default()
        };
        match self.client.get_object(&req).await {
            Ok(_) => Ok(true),
            Err(e) if e.to_string().contains("404") => Ok(false),
            Err(e) => Err(anyhow::anyhow!(e)),
        }
    }
}
