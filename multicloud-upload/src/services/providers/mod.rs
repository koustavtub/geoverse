use crate::models::{ProviderConfig, ProviderResult};
use async_trait::async_trait;
use bytes::Bytes;
use chrono::Utc;
use std::time::Instant;

#[async_trait]
pub trait CloudProvider: Send + Sync {
    fn name(&self) -> &str;
    async fn upload(
        &self,
        object_key: &str,
        content_type: &str,
        data: Bytes,
        attempt: u32,
    ) -> ProviderResult;
    async fn object_exists(&self, object_key: &str) -> anyhow::Result<bool>;
}

pub mod aws;
pub mod azure;
pub mod custom;
pub mod gcs;

pub use aws::AwsProvider;
pub use azure::AzureProvider;
pub use custom::CustomProvider;
pub use gcs::GcsProvider;

/// Build the list of cloud providers for a tenant from their DB configs.
/// Returns (primary_providers, backup_providers)
pub fn build_providers(
    configs: &[ProviderConfig],
    cred_key: &[u8],
) -> (Vec<Box<dyn CloudProvider>>, Vec<Box<dyn CloudProvider>>) {
    let mut primary: Vec<Box<dyn CloudProvider>> = vec![];
    let mut backup: Vec<Box<dyn CloudProvider>> = vec![];

    for cfg in configs.iter().filter(|c| c.enabled) {
        let creds = decrypt_credentials(&cfg.credentials, cred_key);
        let provider: Box<dyn CloudProvider> = match cfg.provider.as_str() {
            "aws"    => Box::new(AwsProvider::from_creds(cfg, creds)),
            "azure"  => Box::new(AzureProvider::from_creds(cfg, creds)),
            "gcs"    => Box::new(GcsProvider::from_creds(cfg, creds)),
            "custom" => Box::new(CustomProvider::from_creds(cfg, creds)),
            other => {
                tracing::warn!(provider = other, "unknown provider type — skipping");
                continue;
            }
        };
        match cfg.role.as_str() {
            "backup" => backup.push(provider),
            _ => primary.push(provider),
        }
    }

    (primary, backup)
}

fn decrypt_credentials(
    enc: &sqlx::types::Json<serde_json::Value>,
    _key: &[u8],
) -> serde_json::Value {
    // In production: AES-256-GCM decrypt here.
    // For now pass through (credentials stored unencrypted in dev).
    enc.0.clone()
}

pub(crate) fn make_result(
    provider: &str,
    role: &str,
    success: bool,
    error: Option<String>,
    attempt: u32,
    start: Instant,
    etag: Option<String>,
) -> ProviderResult {
    ProviderResult {
        provider: provider.to_owned(),
        role: role.to_owned(),
        success,
        error,
        attempt,
        duration_ms: start.elapsed().as_millis() as u64,
        etag,
        timestamp: Utc::now(),
    }
}
