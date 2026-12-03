use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

impl ApiError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self { code: code.into(), message: message.into() }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    Internal(String),
}

impl From<AppError> for ApiError {
    fn from(e: AppError) -> Self {
        match e {
            AppError::Unauthorized(m) => ApiError::new("unauthorized", m),
            AppError::Forbidden(m) => ApiError::new("forbidden", m),
            AppError::NotFound(m) => ApiError::new("not_found", m),
            AppError::Conflict(m) => ApiError::new("conflict", m),
            AppError::Internal(m) => ApiError::new("internal", m),
        }
    }
}
