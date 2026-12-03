use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use shared::dto::Claims;
use shared::errors::AppError;
use crate::auth::ApiErr;
use crate::AppState;

#[derive(Deserialize)]
pub struct LoginRequest { pub external_id: String }

#[derive(Serialize)]
pub struct LoginResponse { pub token: String, pub tag: String }

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiErr> {
    let row = sqlx::query_as::<_, (uuid::Uuid, String)>(
        "SELECT id, tag FROM users WHERE external_id = $1"
    )
    .bind(&req.external_id)
    .fetch_optional(&state.admin_pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let Some((id, tag)) = row else {
        return Err(AppError::Unauthorized("user not found".into()).into());
    };

    let claims = Claims {
        sub: id,
        tag: tag.clone(),
        exp: (chrono::Utc::now() + chrono::Duration::hours(12)).timestamp() as usize,
    };

    let token = jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(state.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(LoginResponse { token, tag }))
}
