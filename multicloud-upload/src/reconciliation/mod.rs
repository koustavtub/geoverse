use crate::services::providers::build_providers;
use crate::AppState;
use chrono::Utc;
use serde_json::Value;
use std::time::Duration;
use tracing::{info, warn, instrument};
use uuid::Uuid;

pub async fn run_loop(state: AppState) {
    let interval = Duration::from_secs(state.config.reconcile_interval_secs);
    info!(interval_secs = interval.as_secs(), "Reconciliation loop started");

    loop {
        tokio::time::sleep(interval).await;
        if let Err(e) = reconcile(&state).await {
            warn!(error = %e, "Reconciliation cycle failed");
        }
    }
}

#[instrument(skip(state))]
async fn reconcile(state: &AppState) -> anyhow::Result<()> {
    // Find uploads that are marked success/partial_success in the last 24h
    let records: Vec<(Uuid, Uuid, String, Value)> = sqlx::query_as(
        r#"SELECT id, tenant_id, object_key, provider_results
           FROM upload_records
           WHERE status IN ('success', 'partial_success')
             AND completed_at > now() - INTERVAL '24 hours'
           LIMIT 100"#,
    )
    .fetch_all(&state.db)
    .await?;

    info!(count = records.len(), "Reconciling upload records");

    let cred_key = hex::decode(&state.config.credentials_encryption_key)
        .unwrap_or_else(|_| vec![0u8; 32]);

    for (upload_id, tenant_id, object_key, _provider_results) in records {
        let provider_configs: Vec<crate::models::ProviderConfig> = sqlx::query_as(
            r#"SELECT id, tenant_id, provider, role, credentials, bucket, region, endpoint, enabled, created_at, updated_at
               FROM provider_configs
               WHERE tenant_id = $1 AND enabled = true"#,
        )
        .bind(tenant_id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

        let (primary, backup) = build_providers(&provider_configs, &cred_key);
        let all_providers: Vec<_> = primary.into_iter().chain(backup.into_iter()).collect();

        let mut drift_detected = false;
        for provider in &all_providers {
            match provider.object_exists(&object_key).await {
                Ok(true) => {
                    info!(
                        upload_id = %upload_id,
                        provider = provider.name(),
                        "object confirmed present"
                    );
                }
                Ok(false) => {
                    warn!(
                        upload_id = %upload_id,
                        object_key = %object_key,
                        provider = provider.name(),
                        "DRIFT DETECTED — object missing from provider"
                    );
                    drift_detected = true;
                }
                Err(e) => {
                    warn!(
                        upload_id = %upload_id,
                        provider = provider.name(),
                        error = %e,
                        "could not verify object — skipping"
                    );
                }
            }
        }

        if drift_detected {
            let _ = sqlx::query(
                "UPDATE upload_records SET status = 'queued', updated_at = $1 WHERE id = $2",
            )
            .bind(Utc::now())
            .bind(upload_id)
            .execute(&state.db)
            .await;
        }
    }

    Ok(())
}
