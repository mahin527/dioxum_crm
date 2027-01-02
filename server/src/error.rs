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

impl AppError {
    /// HTTP status code and client-facing message for this error.
    ///
    /// Internal details (500s) are logged server-side and never sent to the client.
    fn status_and_message(self) -> (StatusCode, String) {
        match self {
            // 400
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            // 401
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Please sign in.".to_string()),
            // 403
            AppError::Forbidden => (
                StatusCode::FORBIDDEN,
                "You do not have access to this resource.".to_string(),
            ),
            // 404
            AppError::NotFound(what) => (StatusCode::NOT_FOUND, format!("{what} not found.")),
            // 409
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg),
            // 500
            AppError::Internal(msg) => {
                tracing::error!("internal error: {msg}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Something went wrong.".to_string(),
                )
            }
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = self.status_and_message();
        // (status, Json(json!({ "error": message }))).into_response()
        IntoResponse::into_response((status, Json(json!({ "error": message }))))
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

// TODO: This is actually a validation task. Once you create `validation.rs`, move it there.
pub fn one_of(value: &str, allowed: &[&str], field: &str) -> AppResult<()> {
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err(AppError::BadRequest(format!(
            "{field} must be one of: {}",
            allowed.join(", ")
        )))
    }
}

pub fn require<'a>(value: &'a str, field: &str) -> AppResult<&'a str> {
    let value = value.trim();
    if value.is_empty() {
        Err(AppError::BadRequest(format!("{field} is required!")))
    } else {
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // blank text should be rejected
    fn blank_text_rejected() {
        assert!(require(" ", "Name").is_err());
        assert!(require("Sarah", "Name").is_ok());
    }

    #[test]
    // only listed values should pass
    fn only_listed_values_pass() {
        assert!(one_of("Sarah", &["Sarah", "John"], "Name").is_ok());
        assert!(one_of("Mary", &["Sarah", "John"], "Name").is_err());
    }

    #[test]
    fn case_must_match_exactly() {
        assert!(one_of("won", &["Won"], "Stage").is_err());
    }
}
