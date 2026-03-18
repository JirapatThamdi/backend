use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    // Database
    pub mongodb_uri: String,
    pub database_name: String,

    // Server
    pub port: String,

    // JWT
    pub jwt_secret: String,
    pub jwt_expiry_hours: i64,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            // Database
            mongo_uri: env::var("MONGODB_URI")
                .unwrap_or_else(|_| "mongodb://localhost:27017".to_string()),
            database_name: env::var("DATABASE_NAME")
                .unwrap_or_else(|_| "todo_app".to_string()),

            // Server
            port: env::var("PORT")
                .unwrap_or_else(|_| "3000".to_string()),

            // JWT
            jwt_secret: env::var("JWT_SECRET")
                .expect("JWT_SECRET must be set"), // Required
            jwt_expiry_hours: env::var("JWT_EXPIRY_HOURS")
                .unwrap_or_else(|_| "24".to_string())
                .parse()
                .expect("JWT_EXPIRY_HOURS must be a number"),
        }
    }
}