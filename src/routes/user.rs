use crate::handlers::user;
use axum::{
    routing::{get, post},
    Router,
};

pub fn router() -> Router {
    Router::new()
        .route("/me", get(user::get_me))
        .route("/verify", get(user::verify_email))
        .route("/password-reset", post(user::request_password_reset))
        .route("/password-reset/confirm", post(user::reset_password))
}
