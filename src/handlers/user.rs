use axum::{
    extract::{Extension, Json, Query},
    response::IntoResponse,
};
use chrono::{Duration, Utc};
use serde::Deserialize;
use sqlx::{Pool, Postgres};
use uuid::Uuid;
use validator::Validate;

use crate::error::{AppError, Result};
use crate::middleware::auth::AuthenticatedUser;
use crate::models::user::UserResponse;
use crate::utils::password::hash_password;

#[derive(Debug, Deserialize)]
pub struct VerifyQuery {
    pub token: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ResetRequest {
    #[validate(email)]
    pub email: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdatePasswordRequest {
    pub token: String,
    #[validate(length(min = 8))]
    pub new_password: String,
}

pub async fn get_me(auth_user: AuthenticatedUser) -> Result<impl IntoResponse> {
    Ok(Json(UserResponse::from(auth_user.0)))
}

pub async fn verify_email(
    Extension(pool): Extension<Pool<Postgres>>,
    Query(query): Query<VerifyQuery>,
) -> Result<impl IntoResponse> {
    let result = sqlx::query(
        "UPDATE users SET is_verified = TRUE, verification_token = NULL WHERE verification_token = $1"
    )
    .bind(&query.token)
    .execute(&pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(
            "Invalid or expired verification token".to_string(),
        ));
    }

    Ok(axum::http::StatusCode::OK)
}

pub async fn request_password_reset(
    Extension(pool): Extension<Pool<Postgres>>,
    Json(payload): Json<ResetRequest>,
) -> Result<impl IntoResponse> {
    payload
        .validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;

    let token = Uuid::new_v4().to_string();
    let expires_at = Utc::now() + Duration::hours(1);

    let result = sqlx::query(
        r#"
        UPDATE users 
        SET password_reset_token = $1, password_reset_expires_at = $2 
        WHERE email = $3
        "#,
    )
    .bind(token.clone())
    .bind(expires_at)
    .bind(payload.email.to_lowercase())
    .execute(&pool)
    .await?;

    if result.rows_affected() > 0 {
        // In a real app, send email here
        tracing::info!(
            "Password reset requested for {}. Token: {}",
            payload.email,
            token
        );
    }

    // Always 200 to prevent email enumeration
    Ok(axum::http::StatusCode::OK)
}

pub async fn reset_password(
    Extension(pool): Extension<Pool<Postgres>>,
    Json(payload): Json<UpdatePasswordRequest>,
) -> Result<impl IntoResponse> {
    payload
        .validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;

    let hashed_password = hash_password(&payload.new_password)?;

    let result = sqlx::query(
        r#"
        UPDATE users 
        SET password_hash = $1, password_reset_token = NULL, password_reset_expires_at = NULL 
        WHERE password_reset_token = $2 AND password_reset_expires_at > NOW()
        "#,
    )
    .bind(hashed_password)
    .bind(&payload.token)
    .execute(&pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(
            "Invalid or expired reset token".to_string(),
        ));
    }

    Ok(axum::http::StatusCode::OK)
}
