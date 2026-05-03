use config::{Config, ConfigError, Environment, File};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct UploadConfig {
    // server
    pub port: u16,

    // database
    pub database_url: String,
    pub db_max_connections: u32,

    // kafka
    pub kafka_brokers: String,
    pub kafka_topic: String,
    pub kafka_group_id: String,
    pub kafka_dlq_topic: String,

    // auth
    pub jwt_secret: String,

    // observability
    pub otlp_endpoint: String,

    // encryption key for provider credentials (hex-encoded 32-byte key)
    pub credentials_encryption_key: String,

    // reconciliation interval in seconds
    pub reconcile_interval_secs: u64,

    // circuit breaker thresholds
    pub cb_failure_threshold: u32,
    pub cb_reset_timeout_secs: u64,
}

impl UploadConfig {
    pub fn load() -> Result<Self, ConfigError> {
        let _ = dotenvy::dotenv(); // ignore if .env missing
        Config::builder()
            .set_default("port", 8080)?
            .set_default("db_max_connections", 10)?
            .set_default("kafka_topic", "upload-jobs")?
            .set_default("kafka_group_id", "upload-workers")?
            .set_default("kafka_dlq_topic", "upload-dlq")?
            .set_default("otlp_endpoint", "http://localhost:4317")?
            .set_default("reconcile_interval_secs", 300)?
            .set_default("cb_failure_threshold", 5)?
            .set_default("cb_reset_timeout_secs", 60)?
            .add_source(File::with_name("config").required(false))
            .add_source(
                Environment::default()
                    .separator("__")
                    .try_parsing(true),
            )
            .build()?
            .try_deserialize()
    }
}
