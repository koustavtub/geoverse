use crate::models::{ProviderResult, UploadStatus};
use crate::services::circuit_breaker::CircuitBreakerRegistry;
use crate::services::providers::CloudProvider;
use bytes::Bytes;
use futures::future::join_all;
use std::sync::Arc;
use tracing::{info, warn, instrument};

pub struct UploadOrchestrator {
    pub primary: Vec<Box<dyn CloudProvider>>,
    pub backup: Vec<Box<dyn CloudProvider>>,
    pub circuit_breakers: Arc<CircuitBreakerRegistry>,
}

pub struct OrchestrationResult {
    pub status: UploadStatus,
    pub provider_results: Vec<ProviderResult>,
}

impl UploadOrchestrator {
    pub fn new(
        primary: Vec<Box<dyn CloudProvider>>,
        backup: Vec<Box<dyn CloudProvider>>,
        circuit_breakers: Arc<CircuitBreakerRegistry>,
    ) -> Self {
        Self { primary, backup, circuit_breakers }
    }

    #[instrument(skip(self, data), fields(object_key, attempt))]
    pub async fn run(
        &self,
        upload_id: &str,
        object_key: &str,
        content_type: &str,
        data: Bytes,
        attempt: u32,
    ) -> OrchestrationResult {
        let mut all_results: Vec<ProviderResult> = vec![];

        // ── Primary uploads (must all succeed for full success) ──────────────
        let primary_futures: Vec<_> = self
            .primary
            .iter()
            .map(|p| {
                let p_name = p.name().to_owned();
                let cb = self.circuit_breakers.clone();
                let data = data.clone();
                let key = object_key.to_owned();
                let ct = content_type.to_owned();
                async move {
                    if !cb.is_allowed(&p_name).await {
                        warn!(provider = %p_name, "circuit breaker open — skipping primary");
                        return None;
                    }
                    let result = p.upload(&key, &ct, data, attempt).await;
                    if result.success {
                        cb.record_success(&p_name).await;
                    } else {
                        cb.record_failure(&p_name).await;
                    }
                    Some(result)
                }
            })
            .collect();

        let primary_results: Vec<Option<ProviderResult>> = join_all(primary_futures).await;
        let primary_ok = primary_results
            .iter()
            .filter_map(|r| r.as_ref())
            .all(|r| r.success);

        all_results.extend(primary_results.into_iter().flatten());

        // ── Backup uploads (best-effort) ─────────────────────────────────────
        let backup_futures: Vec<_> = self
            .backup
            .iter()
            .map(|p| {
                let p_name = p.name().to_owned();
                let cb = self.circuit_breakers.clone();
                let data = data.clone();
                let key = object_key.to_owned();
                let ct = content_type.to_owned();
                async move {
                    if !cb.is_allowed(&p_name).await {
                        warn!(provider = %p_name, "circuit breaker open — skipping backup");
                        return None;
                    }
                    let result = p.upload(&key, &ct, data, attempt).await;
                    if result.success {
                        cb.record_success(&p_name).await;
                    } else {
                        cb.record_failure(&p_name).await;
                    }
                    Some(result)
                }
            })
            .collect();

        let backup_results: Vec<Option<ProviderResult>> = join_all(backup_futures).await;
        let backup_ok = backup_results
            .iter()
            .filter_map(|r| r.as_ref())
            .all(|r| r.success);

        all_results.extend(backup_results.into_iter().flatten());

        // ── Determine final status ────────────────────────────────────────────
        let status = if self.primary.is_empty() && self.backup.is_empty() {
            UploadStatus::Failed
        } else if primary_ok && (self.backup.is_empty() || backup_ok) {
            UploadStatus::Success
        } else if primary_ok && !backup_ok {
            // Degraded mode: primary durable, backup lagging
            info!(upload_id, "degraded mode — primary succeeded but backup failed");
            UploadStatus::PartialSuccess
        } else {
            UploadStatus::Failed
        };

        OrchestrationResult { status, provider_results: all_results }
    }
}
