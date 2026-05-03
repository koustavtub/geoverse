use axum::{
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,           // user_id
    pub tenant_id: Uuid,
    pub email: String,
    pub role: String,
    pub exp: usize,
    pub iat: usize,
}

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub email: String,
    pub role: String,
}

pub struct AuthError(StatusCode, &'static str);

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

/// Axum extractor: requires a valid JWT Bearer token.
/// Pulls JWT_SECRET from the environment at extraction time.
/// In production the AppState would carry the decoded key.
#[axum::async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AuthError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AuthError(StatusCode::UNAUTHORIZED, "missing bearer token"))?;

        let secret = std::env::var("JWT_SECRET")
            .map_err(|_| AuthError(StatusCode::INTERNAL_SERVER_ERROR, "auth misconfigured"))?;

        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::new(Algorithm::HS256),
        )
        .map_err(|_| AuthError(StatusCode::UNAUTHORIZED, "invalid or expired token"))?;

        let claims = token_data.claims;
        let user_id = claims
            .sub
            .parse::<Uuid>()
            .map_err(|_| AuthError(StatusCode::UNAUTHORIZED, "malformed claims"))?;

        Ok(AuthUser {
            user_id,
            tenant_id: claims.tenant_id,
            email: claims.email,
            role: claims.role,
        })
    }
}

// ── Token issuance (used by login handler) ───────────────────────────────────

use chrono::{Duration, Utc};
use jsonwebtoken::{encode, EncodingKey, Header};

pub fn issue_token(
    user_id: Uuid,
    tenant_id: Uuid,
    email: &str,
    role: &str,
    secret: &str,
    ttl_hours: i64,
) -> anyhow::Result<String> {
    let now = Utc::now();
    let exp = (now + Duration::hours(ttl_hours)).timestamp() as usize;
    let claims = Claims {
        sub: user_id.to_string(),
        tenant_id,
        email: email.to_owned(),
        role: role.to_owned(),
        exp,
        iat: now.timestamp() as usize,
    };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )?;
    Ok(token)
}

// ── Password hashing (argon2 not in deps — use sha256 + salt for now) ───────
// NOTE: Replace with argon2 in production.

use sha2::{Digest, Sha256};

pub fn hash_password(password: &str, salt: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!("{}{}", salt, password));
    hex::encode(hasher.finalize())
}

pub fn verify_password(password: &str, salt: &str, hash: &str) -> bool {
    hash_password(password, salt) == hash
}
