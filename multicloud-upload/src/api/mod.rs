use crate::auth::{issue_token, verify_password, AuthUser};
use crate::models::UploadJob;
use crate::queue::KafkaPublisher;
use crate::AppState;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use base64::Engine;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uuid::Uuid;

// ── Health ────────────────────────────────────────────────────────────────────

pub async fn health(State(state): State<AppState>) -> impl IntoResponse {
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => (StatusCode::OK, Json(json!({ "status": "ok" }))),
        Err(_) => (StatusCode::SERVICE_UNAVAILABLE, Json(json!({ "status": "degraded" }))),
    }
}

// ── Auth: Login ───────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> impl IntoResponse {
    let row = sqlx::query_as::<_, (Uuid, Uuid, String, String)>(
        "SELECT id, tenant_id, password_hash, role FROM users WHERE email = $1",
    )
    .bind(&body.email)
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None);

    let Some((user_id, tenant_id, password_hash, role)) = row else {
        return (StatusCode::UNAUTHORIZED, Json(json!({ "error": "invalid credentials" }))).into_response();
    };

    if !verify_password(&body.password, &body.email, &password_hash) {
        return (StatusCode::UNAUTHORIZED, Json(json!({ "error": "invalid credentials" }))).into_response();
    }

    match issue_token(user_id, tenant_id, &body.email, &role, &state.config.jwt_secret, 24) {
        Ok(token) => (
            StatusCode::OK,
            Json(json!({
                "token": token,
                "user_id": user_id,
                "tenant_id": tenant_id,
                "role": role,
            })),
        )
            .into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "token error" }))).into_response(),
    }
}

// ── Upload: Request ───────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct UploadRequest {
    pub object_key: String,
    pub content_type: Option<String>,
    pub size_bytes: i64,
    pub checksum_sha256: Option<String>,
    pub data_base64: String,
    pub metadata: Option<Value>,
    pub idempotency_key: Option<String>,
}

pub async fn request_upload(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<UploadRequest>,
) -> impl IntoResponse {
    // Compute or use provided checksum
    let checksum = if let Some(c) = body.checksum_sha256.filter(|s| !s.is_empty()) {
        c
    } else {
        let raw = base64::engine::general_purpose::STANDARD
            .decode(&body.data_base64)
            .unwrap_or_default();
        let mut h = Sha256::new();
        h.update(&raw);
        hex::encode(h.finalize())
    };

    // Build idempotency key
    let idempotency_key = body.idempotency_key.unwrap_or_else(|| {
        format!("{}:{}:{}", auth.tenant_id, body.object_key, checksum)
    });

    // Idempotency check
    let existing: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT id, status::text FROM upload_records WHERE idempotency_key = $1",
    )
    .bind(&idempotency_key)
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None);

    if let Some((existing_id, existing_status)) = existing {
        return (
            StatusCode::OK,
            Json(json!({
                "upload_id": existing_id,
                "idempotency_key": idempotency_key,
                "status": existing_status,
                "note": "idempotent — existing record returned"
            })),
        )
            .into_response();
    }

    let upload_id = Uuid::new_v4();
    let content_type = body.content_type.unwrap_or_else(|| "application/octet-stream".into());
    let metadata = body.metadata.unwrap_or(json!({}));

    if let Err(e) = sqlx::query(
        r#"INSERT INTO upload_records
           (id, idempotency_key, tenant_id, object_key, content_type, size_bytes, checksum_sha256,
            status, provider_results, metadata, attempt, created_at, updated_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, 'queued', '[]', $8, 0, now(), now())"#,
    )
    .bind(upload_id)
    .bind(&idempotency_key)
    .bind(auth.tenant_id)
    .bind(&body.object_key)
    .bind(&content_type)
    .bind(body.size_bytes)
    .bind(&checksum)
    .bind(&metadata)
    .execute(&state.db)
    .await
    {
        tracing::error!(error = %e, "failed to insert upload record");
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "db error" }))).into_response();
    }

    // Enqueue to Kafka
    let job = UploadJob {
        upload_id,
        idempotency_key: idempotency_key.clone(),
        tenant_id: auth.tenant_id,
        object_key: body.object_key.clone(),
        content_type: content_type.clone(),
        size_bytes: body.size_bytes,
        checksum_sha256: checksum,
        data_base64: body.data_base64,
        metadata,
    };

    let publisher = KafkaPublisher::new(
        &state.config.kafka_brokers,
        &state.config.kafka_topic,
        &state.config.kafka_dlq_topic,
    );

    match publisher {
        Ok(p) => {
            if let Err(e) = p.publish(&job).await {
                tracing::error!(upload_id = %upload_id, error = %e, "failed to enqueue job");
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "enqueue failed" }))).into_response();
            }
        }
        Err(e) => {
            tracing::error!(error = %e, "failed to create kafka publisher");
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "queue unavailable" }))).into_response();
        }
    }

    (
        StatusCode::ACCEPTED,
        Json(json!({
            "upload_id": upload_id,
            "idempotency_key": idempotency_key,
            "status": "queued"
        })),
    )
        .into_response()
}

// ── Upload: Status ────────────────────────────────────────────────────────────

pub async fn upload_status(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(upload_id): Path<Uuid>,
) -> impl IntoResponse {
    let row: Option<(Uuid, String, String, i64, String, Value, i32, chrono::DateTime<Utc>, Option<chrono::DateTime<Utc>>)> =
        sqlx::query_as(
            r#"SELECT id, object_key, status::text, size_bytes, content_type,
                      provider_results, attempt, created_at, completed_at
               FROM upload_records
               WHERE id = $1 AND tenant_id = $2"#,
        )
        .bind(upload_id)
        .bind(auth.tenant_id)
        .fetch_optional(&state.db)
        .await
        .unwrap_or(None);

    match row {
        None => (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response(),
        Some((id, object_key, status, size_bytes, content_type, provider_results, attempt, created_at, completed_at)) => (
            StatusCode::OK,
            Json(json!({
                "upload_id": id,
                "object_key": object_key,
                "status": status,
                "size_bytes": size_bytes,
                "content_type": content_type,
                "attempt": attempt,
                "provider_results": provider_results,
                "created_at": created_at,
                "completed_at": completed_at,
            })),
        )
            .into_response(),
    }
}

// ── Upload: List ──────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct ListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

pub async fn list_uploads(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<ListQuery>,
) -> impl IntoResponse {
    let limit = q.limit.unwrap_or(20).min(100);
    let offset = (q.page.unwrap_or(1) - 1) * limit;

    let rows: Vec<(Uuid, String, String, i64, String, i32, chrono::DateTime<Utc>, Option<chrono::DateTime<Utc>>)> =
        sqlx::query_as(
            r#"SELECT id, object_key, content_type, size_bytes, status::text,
                      attempt, created_at, completed_at
               FROM upload_records
               WHERE tenant_id = $1
               ORDER BY created_at DESC
               LIMIT $2 OFFSET $3"#,
        )
        .bind(auth.tenant_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

    let items: Vec<_> = rows
        .into_iter()
        .map(|(id, object_key, content_type, size_bytes, status, attempt, created_at, completed_at)| {
            json!({
                "upload_id": id,
                "object_key": object_key,
                "content_type": content_type,
                "size_bytes": size_bytes,
                "status": status,
                "attempt": attempt,
                "created_at": created_at,
                "completed_at": completed_at,
            })
        })
        .collect();

    (StatusCode::OK, Json(json!({ "items": items, "limit": limit, "offset": offset }))).into_response()
}

// ── Admin: Create Tenant ──────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct CreateTenantRequest {
    pub name: String,
    pub slug: String,
    pub plan: Option<String>,
    pub admin_email: String,
    pub admin_password: String,
}

pub async fn create_tenant(
    State(state): State<AppState>,
    Json(body): Json<CreateTenantRequest>,
) -> impl IntoResponse {
    let tenant_id = Uuid::new_v4();
    let plan = body.plan.unwrap_or_else(|| "free".into());

    let r = sqlx::query(
        "INSERT INTO tenants (id, name, slug, plan) VALUES ($1, $2, $3, $4::tenant_plan)",
    )
    .bind(tenant_id)
    .bind(&body.name)
    .bind(&body.slug)
    .bind(&plan)
    .execute(&state.db)
    .await;

    if let Err(e) = r {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response();
    }

    let user_id = Uuid::new_v4();
    let pw_hash = crate::auth::hash_password(&body.admin_password, &body.admin_email);
    let _ = sqlx::query(
        "INSERT INTO users (id, tenant_id, email, password_hash, role) VALUES ($1, $2, $3, $4, 'admin')",
    )
    .bind(user_id)
    .bind(tenant_id)
    .bind(&body.admin_email)
    .bind(&pw_hash)
    .execute(&state.db)
    .await;

    (
        StatusCode::CREATED,
        Json(json!({ "tenant_id": tenant_id, "user_id": user_id })),
    )
        .into_response()
}

// ── Admin: Create Provider Config ─────────────────────────────────────────────

#[derive(Deserialize)]
pub struct CreateProviderRequest {
    pub provider: String,
    pub role: String,
    pub credentials: Value,
    pub bucket: String,
    pub region: Option<String>,
    pub endpoint: Option<String>,
}

pub async fn create_provider_config(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<CreateProviderRequest>,
) -> impl IntoResponse {
    let id = Uuid::new_v4();
    let r = sqlx::query(
        r#"INSERT INTO provider_configs (id, tenant_id, provider, role, credentials, bucket, region, endpoint)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"#,
    )
    .bind(id)
    .bind(auth.tenant_id)
    .bind(&body.provider)
    .bind(&body.role)
    .bind(&body.credentials)
    .bind(&body.bucket)
    .bind(&body.region)
    .bind(&body.endpoint)
    .execute(&state.db)
    .await;

    match r {
        Ok(_) => (StatusCode::CREATED, Json(json!({ "id": id }))).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({ "error": e.to_string() }))).into_response(),
    }
}
