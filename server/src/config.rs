// Settings read from environment variables
use std::env;
use std::path::PathBuf;

pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub port: u16,
    pub admin_name: String,
    pub admin_email: String,
    pub admin_password: String,
    pub static_dir: Option<PathBuf>,
}

impl Config {
    pub fn from_env() -> Self {
        let jwt_secret = required("JWT_SECRET");
        assert!(
            jwt_secret.len() >= 32,
            "JWT_SECRET must be at least 32 characters"
        );

        Self {
            database_url: required("DATABASE_URL"),
            jwt_secret,
            port: env::var("PORT")
                .map(|p| p.parse().expect("PORT must be a number"))
                .unwrap_or(8084),
            admin_name: env::var("ADMIN_NAME").unwrap_or_else(|_| "Admin".into()),
            admin_email: env::var("ADMIN_EMAIL").unwrap_or_else(|_| "admin@crm.local".into()),
            admin_password: required("ADMIN_PASSWORD"),
            static_dir: env::var("STATIC_DIR")
                .ok()
                .filter(|d| !d.is_empty())
                .map(PathBuf::from),
        }
    }
}

fn required(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("{name} is required"))
}
