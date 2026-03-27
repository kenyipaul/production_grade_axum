use crate::error::AppError;
use crate::middleware::auth::AuthenticatedUser;
use axum::{body::Body, http::Request, middleware::Next, response::Response};

pub async fn admin_only(
    auth_user: AuthenticatedUser,
    req: Request<Body>,
    next: Next,
) -> Result<Response, AppError> {
    if auth_user.0.role != "admin" {
        return Err(AppError::Forbidden("Admin access required".to_string()));
    }
    Ok(next.run(req).await)
}
