use axum::{Json, extract::State};
use serde_json::{Value, json};

use crate::error::AppResult;
use crate::state::AppState;

// Open to everyone, doesn't touch the database
pub async fn health() -> Json<Value> {
    Json(json!({"status": "ok"}))
}

// With database, it works without exposing it
pub async fn ready(State(state): State<AppState>) -> AppResult<Json<Value>> {
    sqlx::query("SELECT 1").execute(&state.db).await?;
    Ok(Json(json!({"status": "ok", "database": "ready"})))
}
