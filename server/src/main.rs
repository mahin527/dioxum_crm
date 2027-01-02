// Dioxum CRM API Server

// Startup order read config -> connect to Postgres -> run migration
// Create the first admin (if needed)
mod config;
mod error;
mod handlers;
mod state;
use crate::config::Config;
// a pool is something that keeps a few database connections open and shares them
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    // load .env
    dotenvy::dotenv().ok();

    // for logs
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env();

    // pool implementation
    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await
        .expect("Failed to connect to database!");

    // migration
    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("Failed to run migrations!");

    tracing::info!("database is ready!")
}
