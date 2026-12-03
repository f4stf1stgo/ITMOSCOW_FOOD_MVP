use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use shared::dto::Claims;
use shared::errors::{ApiError, AppError};
use crate::AppState;

// Оборачиваем AppError в локальный тип, чтобы можно было реализовать IntoResponse
// (orphan rule не даёт impl IntoResponse for AppError напрямую — оба чужие).
pub struct ApiErr(pub AppError);
impl From<AppError> for ApiErr { fn from(e: AppError) -> Self { ApiErr(e) } }
impl IntoResponse for ApiErr {
    fn into_response(self) -> Response {
        let api: ApiError = self.0.into();
        let status = match api.code.as_str() {
            "unauthorized" => StatusCode::UNAUTHORIZED,
            "forbidden"    => StatusCode::FORBIDDEN,
            "not_found"    => StatusCode::NOT_FOUND,
            "conflict"     => StatusCode::CONFLICT,
            "validation"   => StatusCode::BAD_REQUEST,
            _              => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status, Json(api)).into_response()
    }
}

pub async fn tag_guard(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();

    if path == "/api/auth/login" {
        return next.run(req).await;
    }

    if path.starts_with("/api/integration") {
        let svc = std::env::var("SERVICE_TOKEN").unwrap_or_default();
        let got = req.headers().get("x-service-token")
            .and_then(|v| v.to_str().ok()).unwrap_or("");
        if got != svc {
            return (StatusCode::UNAUTHORIZED,
                Json(ApiError::new("bad_service_token", "invalid service token"))).into_response();
        }
        return next.run(req).await;
    }

    let token = match req.headers().get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
    {
        Some(t) => t.to_string(),
        None => return (StatusCode::UNAUTHORIZED,
            Json(ApiError::new("missing_token", "Authorization: Bearer <token> required")))
            .into_response(),
    };

    let decoded = match jsonwebtoken::decode::<Claims>(
        &token,
        &jsonwebtoken::DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &jsonwebtoken::Validation::default(),
    ) {
        Ok(t) => t,
        Err(e) => return (StatusCode::UNAUTHORIZED,
            Json(ApiError::new("invalid_token", e.to_string()))).into_response(),
    };

    let required = if path.starts_with("/api/me/") { Some("student") }
        else if path.starts_with("/api/curator/") { Some("kurator_user") }
        else if path.starts_with("/api/verify-qr") { Some("qr_check") }
        else if path.starts_with("/api/admin/") { Some("admin") }
        else { None };

    if let Some(tag) = required {
        if decoded.claims.tag != tag {
            return (StatusCode::FORBIDDEN,
                Json(ApiError::new("wrong_tag",
                    format!("need tag={tag}, got={}", decoded.claims.tag)))).into_response();
        }
    }

    req.extensions_mut().insert(decoded.claims);
    next.run(req).await
}
