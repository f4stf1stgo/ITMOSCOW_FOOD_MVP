use axum::{extract::{Query, State}, Extension, Json};
use serde::{Deserialize, Serialize};
use shared::dto::Claims;
use shared::errors::AppError;
use crate::auth::ApiErr;
use crate::handlers::admin::load_or_create_active;
use crate::quota::largest_remainder;
use crate::AppState;

#[derive(Debug, Serialize)]
pub struct StreamDto { pub id: uuid::Uuid, pub name: String }

pub async fn streams(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<StreamDto>>, ApiErr> {
    let rows: Vec<(uuid::Uuid, String)> = sqlx::query_as(
        "SELECT s.id, s.name FROM streams s \
         JOIN curator_streams cs ON cs.stream_id = s.id \
         WHERE cs.user_id = $1"
    )
    .bind(claims.sub)
    .fetch_all(&state.admin_pool).await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|(id, name)| StreamDto { id, name }).collect()))
}

#[derive(Debug, Deserialize)]
pub struct RunsQuery { pub date: chrono::NaiveDate, pub stream_id: uuid::Uuid }

#[derive(Debug, Serialize)]
pub struct RunsResponse {
    pub weights: Vec<f64>, pub total_present: usize, pub quotas: Vec<usize>,
}

pub async fn runs(
    State(state): State<AppState>,
    Query(q): Query<RunsQuery>,
) -> Result<Json<RunsResponse>, ApiErr> {
    let (_, weights) = load_or_create_active(&state).await?;

    let (total,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM attendance_records a \
         JOIN groups g ON g.id = a.group_id \
         WHERE a.attendance_date = $1 AND g.stream_id = $2 AND a.status = 'present'"
    )
    .bind(q.date).bind(q.stream_id)
    .fetch_one(&state.admin_pool).await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let n = total as usize;
    let quotas = largest_remainder(n, &weights);
    Ok(Json(RunsResponse { weights, total_present: n, quotas }))
}
