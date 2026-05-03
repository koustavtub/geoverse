use crate::models::{ProviderConfig, ProviderResult};
use crate::services::providers::{make_result, CloudProvider};
use async_trait::async_trait;
use bytes::Bytes;
use reqwest::Client;
use std::time::Instant;

pub struct CustomProvider {
    client: Client,
    endpoint: String,
    bucket: String,
    role: String,
    api_key: Option<String>,
}

impl CustomProvider {
    pub fn from_creds(cfg: &ProviderConfig, creds: serde_json::Value) -> Self {
        let api_key = creds["api_key"].as_str().map(|s| s.to_owned());
        Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
                .expect("reqwest client"),
            endpoint: cfg.endpoint.clone().unwrap_or_default(),
            bucket: cfg.bucket.clone(),
            role: cfg.role.clone(),
            api_key,
        }
    }
}

#[async_trait]
impl CloudProvider for CustomProvider {
    fn name(&self) -> &str {
        "custom"
    }

    async fn upload(
        &self,
        object_key: &str,
        content_type: &str,
        data: Bytes,
        attempt: u32,
    ) -> ProviderResult {
        let start = Instant::now();
        let url = format!("{}/{}/{}", self.endpoint.trim_end_matches('/'), self.bucket, object_key);

        let mut req = self.client.put(&url).header("Content-Type", content_type);
        if let Some(key) = &self.api_key {
            req = req.header("Authorization", format!("Bearer {}", key));
        }

        let result = req.body(data).send().await;
        match result {
            Ok(resp) if resp.status().is_success() => {
                let etag = resp
                    .headers()
                    .get("etag")
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.to_owned());
                make_result("custom", &self.role, true, None, attempt, start, etag)
            }
            Ok(resp) => make_result(
                "custom",
                &self.role,
                false,
                Some(format!("HTTP {}", resp.status())),
                attempt,
                start,
                None,
            ),
            Err(e) => make_result("custom", &self.role, false, Some(e.to_string()), attempt, start, None),
        }
    }

    async fn object_exists(&self, object_key: &str) -> anyhow::Result<bool> {
        let url = format!("{}/{}/{}", self.endpoint.trim_end_matches('/'), self.bucket, object_key);
        let mut req = self.client.head(&url);
        if let Some(key) = &self.api_key {
            req = req.header("Authorization", format!("Bearer {}", key));
        }
        let resp = req.send().await?;
        Ok(resp.status().is_success())
    }
}
