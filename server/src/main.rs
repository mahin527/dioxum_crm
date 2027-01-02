// Dioxum CRM API Server

// Startup order read config -> connect to Postgres -> run migration
// Create the first admin (if needed)
mod config;
mod error;
mod handlers;
mod routes;
mod state;
mod validation;
use crate::config::Config;
use crate::state::AppState;

// a pool is something that keeps a few database connections open and shares them
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    // load .env
    dotenvy::dotenv().ok();

    // for logs
    // a malformed RUST_LOG should not fail silently, warn and fall back to info
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|err| {
        eprintln!("invalid RUST_LOG ({err}), falling back to info");
        EnvFilter::new("info")
    });

    tracing_subscriber::fmt().with_env_filter(filter).init();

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

    tracing::info!("database is ready!");

    let state = AppState {
        db,
        jwt_secret: config.jwt_secret,
    };

    let app = routes::router(state);

    let address = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .expect("Could not bind to the port");

    tracing::info!("listening on {}", address);

    axum::serve(listener, app)
        .await
        .expect("Could not start the server!");
}
