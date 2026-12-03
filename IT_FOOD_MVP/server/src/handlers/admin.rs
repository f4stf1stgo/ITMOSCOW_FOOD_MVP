use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use shared::errors::AppError;
use crate::auth::ApiErr;
use crate::quota::largest_remainder;
use crate::AppState;

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Weights { Preset45_45_10, Preset33_33_33, Custom(Vec<f64>) }

#[derive(Debug, Deserialize)]
pub struct SetRulesRequest { pub name: String, pub weights: Weights }

#[derive(Debug, Serialize)]
pub struct RulesResponse {
    pub id: uuid::Uuid, pub name: String,
    pub weights: Vec<f64>, pub active: bool,
}

fn resolve_weights(w: &Weights) -> Result<Vec<f64>, AppError> {
    let v = match w {
        Weights::Preset45_45_10 => vec![0.45, 0.45, 0.10],
        Weights::Preset33_33_33 => vec![1.0/3.0, 1.0/3.0, 1.0/3.0],
        Weights::Custom(x) => x.clone(),
    };
    if v.is_empty() || v.iter().any(|x| *x < 0.0) || v.iter().sum::<f64>() <= 0.0 {
        return Err(AppError::Conflict(
            "weights must be non-empty, non-negative, sum>0".into()));
    }
    Ok(v)
}

pub async fn set_rules(
    State(state): State<AppState>,
    Json(req): Json<SetRulesRequest>,
) -> Result<Json<RulesResponse>, ApiErr> {
    let weights = resolve_weights(&req.weights)?;
    let mut tx = state.admin_pool.begin().await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    sqlx::query("UPDATE distribution_rules SET active = false WHERE active = true")
        .execute(&mut *tx).await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let rules_json = json!({ "weights": weights });
    let (id,): (uuid::Uuid,) = sqlx::query_as(
        "INSERT INTO distribution_rules (name, rules, active) VALUES ($1, $2, true) RETURNING id"
    )
    .bind(&req.name).bind(&rules_json)
    .fetch_one(&mut *tx).await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    tx.commit().await.map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(RulesResponse { id, name: req.name, weights, active: true }))
}

pub async fn get_rules(
    State(state): State<AppState>,
) -> Result<Json<RulesResponse>, ApiErr> {
    let row: Option<(uuid::Uuid, String, Value)> = sqlx::query_as(
        "SELECT id, name, rules FROM distribution_rules \
         WHERE active = true ORDER BY created_at DESC LIMIT 1"
    )
    .fetch_optional(&state.admin_pool).await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    match row {
        Some((id, name, rules)) => {
            let weights: Vec<f64> = rules.get("weights")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_f64()).collect())
                .unwrap_or_default();
            Ok(Json(RulesResponse { id, name, weights, active: true }))
        }
        None => Ok(Json(RulesResponse {
            id: uuid::Uuid::nil(), name: "default 45/45/10".into(),
            weights: vec![0.45, 0.45, 0.10], active: false,
        })),
    }
}

#[derive(Debug, Deserialize)]
pub struct RunRequest { pub date: chrono::NaiveDate, pub stream_id: uuid::Uuid }

#[derive(Debug, Serialize)]
pub struct RunResponse {
    pub run_id: uuid::Uuid, pub quotas: Vec<usize>,
    pub total_present: usize, pub weights: Vec<f64>,
}

pub async fn run_distribution(
    State(state): State<AppState>,
    Json(req): Json<RunRequest>,
) -> Result<Json<RunResponse>, ApiErr> {
    let (rule_id, weights) = load_or_create_active(&state).await?;

    let (total,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM attendance_records a \
         JOIN groups g ON g.id = a.group_id \
         WHERE a.attendance_date = $1 AND g.stream_id = $2 AND a.status = 'present'"
    )
    .bind(req.date).bind(req.stream_id)
    .fetch_one(&state.admin_pool).await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let n = total as usize;
    let quotas = largest_remainder(n, &weights);

    let (run_id,): (uuid::Uuid,) = sqlx::query_as(
        "INSERT INTO distribution_runs (run_date, stream_id, rule_id, status) \
         VALUES ($1, $2, $3, 'draft') RETURNING id"
    )
    .bind(req.date).bind(req.stream_id).bind(rule_id)
    .fetch_one(&state.admin_pool).await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(RunResponse { run_id, quotas, total_present: n, weights }))
}

pub async fn containers() -> Result<Json<Value>, ApiErr> {
    Ok(Json(json!([])))
}

pub(crate) async fn load_or_create_active(state: &AppState)
    -> Result<(uuid::Uuid, Vec<f64>), AppError>
{
    let row: Option<(uuid::Uuid, Value)> = sqlx::query_as(
        "SELECT id, rules FROM distribution_rules \
         WHERE active = true ORDER BY created_at DESC LIMIT 1"
    )
    .fetch_optional(&state.admin_pool).await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    match row {
        Some((id, rules)) => {
            let w: Vec<f64> = rules.get("weights").and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_f64()).collect())
                .unwrap_or_else(|| vec![0.45, 0.45, 0.10]);
            Ok((id, w))
        }
        None => {
            let (id,): (uuid::Uuid,) = sqlx::query_as(
                "INSERT INTO distribution_rules (name, rules, active) \
                 VALUES ($1, $2, true) RETURNING id"
            )
            .bind("default 45/45/10")
            .bind(json!({ "weights": [0.45, 0.45, 0.10] }))
            .fetch_one(&state.admin_pool).await
            .map_err(|e| AppError::Internal(e.to_string()))?;
            Ok((id, vec![0.45, 0.45, 0.10]))
        }
    }
}
