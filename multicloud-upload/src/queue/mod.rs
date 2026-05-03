use crate::models::UploadJob;
use rdkafka::{
    config::ClientConfig,
    producer::{FutureProducer, FutureRecord},
};
use std::time::Duration;
use tracing::{error, info, instrument};

pub struct KafkaPublisher {
    producer: FutureProducer,
    topic: String,
    dlq_topic: String,
}

impl KafkaPublisher {
    pub fn new(brokers: &str, topic: &str, dlq_topic: &str) -> anyhow::Result<Self> {
        let producer: FutureProducer = ClientConfig::new()
            .set("bootstrap.servers", brokers)
            .set("message.timeout.ms", "10000")
            .set("acks", "all")
            .set("enable.idempotence", "true")
            .create()?;

        Ok(Self {
            producer,
            topic: topic.to_owned(),
            dlq_topic: dlq_topic.to_owned(),
        })
    }

    #[instrument(skip(self, job), fields(upload_id = %job.upload_id, tenant_id = %job.tenant_id))]
    pub async fn publish(&self, job: &UploadJob) -> anyhow::Result<()> {
        let payload = serde_json::to_string(job)?;
        let upload_id_str = job.upload_id.to_string();
        let record = FutureRecord::to(&self.topic)
            .payload(payload.as_bytes())
            .key(upload_id_str.as_str());

        self.producer
            .send(record, Duration::from_secs(10))
            .await
            .map_err(|(e, _)| anyhow::anyhow!("kafka send failed: {}", e))?;

        info!(upload_id = %job.upload_id, "job enqueued to kafka");
        Ok(())
    }

    #[instrument(skip(self, job), fields(upload_id = %job.upload_id))]
    pub async fn publish_to_dlq(&self, job: &UploadJob, reason: &str) -> anyhow::Result<()> {
        let mut payload_map = serde_json::to_value(job)?;
        payload_map["dlq_reason"] = serde_json::Value::String(reason.to_owned());
        let payload = serde_json::to_string(&payload_map)?;
        let upload_id_str = job.upload_id.to_string();
        let record = FutureRecord::to(&self.dlq_topic)
            .payload(payload.as_bytes())
            .key(upload_id_str.as_str());

        self.producer
            .send(record, Duration::from_secs(10))
            .await
            .map_err(|(e, _)| anyhow::anyhow!("kafka dlq send failed: {}", e))?;

        error!(upload_id = %job.upload_id, reason, "job routed to DLQ");
        Ok(())
    }
}
