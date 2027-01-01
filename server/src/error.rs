// One error type for the whole API

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    Unauthorized,
    Forbidden,
    NotFound(&'static str),
    Conflict(String),
    Internal(String),
}

pub type AppResult<T> = Result<T, AppError>;

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            // 400
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            // 401
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Please sign in".to_string()),
            // 403
            AppError::Forbidden => (
                StatusCode::FORBIDDEN,
                "You do not have access to this resource".to_string(),
            ),
            // 404
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, format!("{msg} not found")),
            // 409
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg),
            // 500
            AppError::Internal(msg) => {
                tracing::error!("internal error: {msg}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Something went wrong!".to_string(),
                )
            }
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}
