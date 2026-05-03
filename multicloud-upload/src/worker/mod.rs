use crate::models::{UploadJob, UploadStatus};
use crate::services::orchestrator::UploadOrchestrator;
use crate::services::providers::build_providers;
use crate::AppState;
use base64::Engine;
use bytes::Bytes;
use chrono::Utc;
use rdkafka::{
    config::ClientConfig,
    consumer::{CommitMode, Consumer, StreamConsumer},
    Message,
};
use serde_json::Value;
use tracing::{error, info, instrument, warn};
use uuid::Uuid;

const MAX_ATTEMPTS: i32 = 5;

pub async fn run_consumer(state: AppState) {
    let cfg = &state.config;
    let consumer: StreamConsumer = ClientConfig::new()
        .set("bootstrap.servers", &cfg.kafka_brokers)
        .set("group.id", &cfg.kafka_group_id)
        .set("auto.offset.reset", "earliest")
        .set("enable.auto.commit", "false")
        .set("session.timeout.ms", "30000")
        .create()
        .expect("failed to create kafka consumer");

    consumer
        .subscribe(&[&cfg.kafka_topic])
        .expect("failed to subscribe to topic");

    info!(topic = %cfg.kafka_topic, "Kafka consumer started");

    loop {
        match consumer.recv().await {
            Err(e) => {
                error!("kafka recv error: {}", e);
            }
            Ok(msg) => {
                let payload = match msg.payload_view::<str>() {
                    Some(Ok(p)) => p.to_owned(),
                    _ => {
                        warn!("received non-UTF8 kafka message — skipping");
                        let _ = consumer.commit_message(&msg, CommitMode::Async);
                        continue;
                    }
                };

                match serde_json::from_str::<UploadJob>(&payload) {
                    Ok(job) => {
                        process_job(&state, job).await;
                    }
                    Err(e) => {
                        error!(error = %e, "failed to deserialize kafka message");
                    }
                }

                let _ = consumer.commit_message(&msg, CommitMode::Async);
            }
        }
    }
}

#[instrument(skip(state, job), fields(
    upload_id  = %job.upload_id,
    tenant_id  = %job.tenant_id,
    object_key = %job.object_key,
))]
async fn process_job(state: &AppState, job: UploadJob) {
    let upload_id = job.upload_id;
    let tenant_id = job.tenant_id;

    // Mark as processing
    let _ = sqlx::query(
        "UPDATE upload_records SET status = 'processing', attempt = attempt + 1, updated_at = now() WHERE id = $1",
    )
    .bind(upload_id)
    .execute(&state.db)
    .await;

    // Check attempt count
    let attempt_row: Option<(i32,)> = sqlx::query_as(
        "SELECT attempt FROM upload_records WHERE id = $1",
    )
    .bind(upload_id)
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None);

    if let Some((attempt,)) = &attempt_row {
        if *attempt > MAX_ATTEMPTS {
            error!(upload_id = %upload_id, "max attempts exceeded — routing to DLQ");
            mark_dead_letter(state, upload_id).await;
            return;
        }
    }

    // Load provider configs
    let provider_configs: Vec<crate::models::ProviderConfig> = sqlx::query_as(
        r#"SELECT id, tenant_id, provider, role, credentials, bucket, region, endpoint, enabled, created_at, updated_at
           FROM provider_configs
           WHERE tenant_id = $1 AND enabled = true"#,
    )
    .bind(tenant_id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let cred_key = hex::decode(&state.config.credentials_encryption_key)
        .unwrap_or_else(|_| vec![0u8; 32]);
    let (primary, backup) = build_providers(&provider_configs, &cred_key);

    // Decode file data
    let data: Bytes = base64::engine::general_purpose::STANDARD
        .decode(&job.data_base64)
        .map(Bytes::from)
        .unwrap_or_default();

    let orchestrator = UploadOrchestrator::new(primary, backup, state.circuit_breakers.clone());
    let attempt = attempt_row.map(|(a,)| a as u32).unwrap_or(1);
    let result = orchestrator
        .run(
            &upload_id.to_string(),
            &job.object_key,
            &job.content_type,
            data,
            attempt,
        )
        .await;

    let results_json = serde_json::to_value(&result.provider_results).unwrap_or_default();
    let completed_at: Option<chrono::DateTime<Utc>> = if result.status == UploadStatus::Success
        || result.status == UploadStatus::PartialSuccess
    {
        Some(Utc::now())
    } else {
        None
    };

    let status_str = match result.status {
        UploadStatus::Success => "success",
        UploadStatus::PartialSuccess => "partial_success",
        _ => "failed",
    };

    let _ = sqlx::query(
        "UPDATE upload_records SET status = $1::upload_status, provider_results = $2, completed_at = $3, updated_at = now() WHERE id = $4",
    )
    .bind(status_str)
    .bind(&results_json)
    .bind(completed_at)
    .bind(upload_id)
    .execute(&state.db)
    .await;

    info!(
        upload_id = %upload_id,
        status = status_str,
        "job processing complete"
    );
}

async fn mark_dead_letter(state: &AppState, upload_id: Uuid) {
    let _ = sqlx::query(
        "UPDATE upload_records SET status = 'dead_letter', updated_at = now() WHERE id = $1",
    )
    .bind(upload_id)
    .execute(&state.db)
    .await;
}
