use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    BadRequest(String),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, body): (StatusCode, Value) = match self {
            ApiError::NotFound(m) => (
                StatusCode::NOT_FOUND,
                json!({ "message": m, "errors": null }),
            ),
            ApiError::Forbidden(m) => (
                StatusCode::FORBIDDEN,
                json!({ "message": m, "errors": null }),
            ),
            ApiError::Conflict(m) => (
                StatusCode::CONFLICT,
                json!({ "message": m, "errors": null }),
            ),
            ApiError::Unauthorized(m) => (
                StatusCode::UNAUTHORIZED,
                json!({ "message": m, "errors": null }),
            ),
            ApiError::BadRequest(m) => (
                StatusCode::BAD_REQUEST,
                json!({ "message": m, "errors": null }),
            ),
            ApiError::Validation(m) => (
                StatusCode::BAD_REQUEST,
                json!({ "message": "Validation failed", "errors": { "general": m } }),
            ),
            ApiError::Internal(e) => {
                tracing::error!("internal error: {e:#}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    json!({ "message": "Request failed", "errors": null }),
                )
            }
        };
        (status, Json(body)).into_response()
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        ApiError::Internal(e.into())
    }
}
