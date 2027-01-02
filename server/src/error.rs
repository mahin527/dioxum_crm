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

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match &err {
            // row not found -> 404
            sqlx::Error::RowNotFound => AppError::NotFound("Record"),
            sqlx::Error::Database(db) => {
                // breaking UNIQUE rule -> 409
                if db.is_unique_violation() {
                    AppError::Conflict("Record already exists".to_string())
                // breaking a CHECK / FK rule -> 400
                } else if db.is_check_violation() || db.is_foreign_key_violation() {
                    AppError::BadRequest("Invalid input".to_string())
                // any other database error -> 500
                } else {
                    AppError::Internal(err.to_string())
                }
            }
            // Anything else -> 500
            _ => AppError::Internal(err.to_string()),
        }
    }
}

pub fn one_of(value: &str, allowed: &[&str], field: &str) -> AppResult<()> {
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err(AppError::BadRequest(format!(
            "{field} must be one of: {} ",
            allowed.join(", ")
        )))
    }
}
