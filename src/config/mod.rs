use serde::Deserialize;
use std::env;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_access_exp: i64,
    pub jwt_refresh_exp: i64,
    pub server_port: u16,
    pub app_env: AppEnv,
}

#[derive(Debug, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AppEnv {
    Development,
    Production,
    Test,
}

impl Config {
    pub fn from_env() -> Result<Self, config::ConfigError> {
        dotenvy::dotenv().ok();

        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let jwt_secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
        let jwt_access_exp = env::var("JWT_ACCESS_EXP")
            .unwrap_or_else(|_| "3600".to_string())
            .parse()
            .expect("JWT_ACCESS_EXP must be a number");
        let jwt_refresh_exp = env::var("JWT_REFRESH_EXP")
            .unwrap_or_else(|_| "604800".to_string())
            .parse()
            .expect("JWT_REFRESH_EXP must be a number");
        let server_port = env::var("PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse()
            .expect("PORT must be a number");
        let app_env = env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());

        let app_env = match app_env.as_str() {
            "production" => AppEnv::Production,
            "test" => AppEnv::Test,
            _ => AppEnv::Development,
        };

        Ok(Config {
            database_url,
            jwt_secret,
            jwt_access_exp,
            jwt_refresh_exp,
            server_port,
            app_env,
        })
    }
}
