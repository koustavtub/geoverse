use crate::models::{ProviderConfig, ProviderResult};
use crate::services::providers::{make_result, CloudProvider};
use async_trait::async_trait;
use aws_config::Region;
use aws_credential_types::provider::SharedCredentialsProvider;
use aws_sdk_s3::{config::Credentials, primitives::ByteStream, Client};
use bytes::Bytes;
use std::time::Instant;
use tokio_retry::{strategy::ExponentialBackoff, Retry};

pub struct AwsProvider {
    client: Client,
    bucket: String,
    role: String,
}

impl AwsProvider {
    pub fn from_creds(cfg: &ProviderConfig, creds: serde_json::Value) -> Self {
        let access_key = creds["access_key_id"].as_str().unwrap_or("").to_owned();
        let secret_key = creds["secret_access_key"].as_str().unwrap_or("").to_owned();
        let region = cfg.region.clone().unwrap_or_else(|| "us-east-1".into());

        let credentials = Credentials::new(access_key, secret_key, None, None, "provider-config");
        let shared = SharedCredentialsProvider::new(credentials);

        let sdk_config = aws_config::SdkConfig::builder()
            .region(Region::new(region))
            .credentials_provider(shared)
            .build();

        Self {
            client: Client::new(&sdk_config),
            bucket: cfg.bucket.clone(),
            role: cfg.role.clone(),
        }
    }
}

#[async_trait]
impl CloudProvider for AwsProvider {
    fn name(&self) -> &str {
        "aws"
    }

    async fn upload(
        &self,
        object_key: &str,
        content_type: &str,
        data: Bytes,
        attempt: u32,
    ) -> ProviderResult {
        let start = Instant::now();
        let bucket = self.bucket.clone();
        let client = self.client.clone();
        let key = object_key.to_owned();
        let ct = content_type.to_owned();
        let bytes = data.clone();

        let strategy = ExponentialBackoff::from_millis(200).take(3);
        let result = Retry::spawn(strategy, || {
            let client = client.clone();
            let bucket = bucket.clone();
            let key = key.clone();
            let ct = ct.clone();
            let bytes = bytes.clone();
            async move {
                client
                    .put_object()
                    .bucket(&bucket)
                    .key(&key)
                    .content_type(&ct)
                    .body(ByteStream::from(bytes))
                    .send()
                    .await
            }
        })
        .await;

        match result {
            Ok(resp) => make_result(
                "aws",
                &self.role,
                true,
                None,
                attempt,
                start,
                resp.e_tag().map(|e| e.to_owned()),
            ),
            Err(e) => make_result("aws", &self.role, false, Some(e.to_string()), attempt, start, None),
        }
    }

    async fn object_exists(&self, object_key: &str) -> anyhow::Result<bool> {
        match self
            .client
            .head_object()
            .bucket(&self.bucket)
            .key(object_key)
            .send()
            .await
        {
            Ok(_) => Ok(true),
            Err(e) if e.to_string().contains("NoSuchKey") => Ok(false),
            Err(e) => Err(anyhow::anyhow!(e)),
        }
    }
}
