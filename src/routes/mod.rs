use crate::config::Config;
use axum::{routing::get, Extension, Router};
use sqlx::{Pool, Postgres};

pub mod auth;
pub mod user;

pub fn create_router(pool: Pool<Postgres>, config: Config) -> Router {
    Router::new()
        .route("/health", get(|| async { "OK" }))
        .nest("/auth", auth::router())
        .nest("/users", user::router())
        .layer(Extension(pool))
        .layer(Extension(config))
}
