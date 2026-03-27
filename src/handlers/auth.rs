use axum::{
    extract::{Extension, Json},
    response::IntoResponse,
};
use axum_extra::extract::cookie::{Cookie, CookieJar};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{Pool, Postgres};
use uuid::Uuid;
use validator::Validate;

use crate::config::Config;
use crate::error::{AppError, Result};
use crate::models::user::{User, UserResponse};
use crate::utils::jwt::create_jwt;
use crate::utils::password::{hash_password, verify_password};

#[derive(Debug, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(email)]
    pub email: String,
    #[validate(length(min = 8))]
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub user: UserResponse,
    pub access_token: String,
}

pub async fn register(
    Extension(pool): Extension<Pool<Postgres>>,
    Json(payload): Json<RegisterRequest>,
) -> Result<impl IntoResponse> {
    payload
        .validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;

    let hashed_password = hash_password(&payload.password)?;
    let verification_token = Uuid::new_v4().to_string();

    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (email, password_hash, verification_token)
        VALUES ($1, $2, $3)
        RETURNING *
        "#,
    )
    .bind(payload.email.to_lowercase())
    .bind(hashed_password)
    .bind(&verification_token)
    .fetch_one(&pool)
    .await
    .map_err(|e| {
        if let sqlx::Error::Database(db_err) = &e {
            if db_err.is_unique_violation() {
                return AppError::Conflict("User already exists".to_string());
            }
        }
        AppError::Database(e)
    })?;

    // In a real app, send email here
    tracing::info!(
        "User created: {}. Verification token: {}",
        user.email,
        verification_token
    );

    Ok((
        axum::http::StatusCode::CREATED,
        Json(UserResponse::from(user)),
    ))
}

pub async fn login(
    Extension(pool): Extension<Pool<Postgres>>,
    Extension(config): Extension<Config>,
    jar: CookieJar,
    Json(payload): Json<LoginRequest>,
) -> Result<impl IntoResponse> {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
        .bind(payload.email.to_lowercase())
        .fetch_optional(&pool)
        .await?
        .ok_or_else(|| AppError::Auth("Invalid credentials".to_string()))?;

    verify_password(&payload.password, &user.password_hash)?;

    if !user.is_verified {
        return Err(AppError::Forbidden("Email not verified".to_string()));
    }

    let access_token = create_jwt(user.id, &config.jwt_secret, config.jwt_access_exp)?;
    let refresh_token = Uuid::new_v4().to_string();
    let expires_at = Utc::now() + Duration::seconds(config.jwt_refresh_exp);

    sqlx::query("INSERT INTO refresh_tokens (user_id, token, expires_at) VALUES ($1, $2, $3)")
        .bind(user.id)
        .bind(&refresh_token)
        .bind(expires_at)
        .execute(&pool)
        .await?;

    let jar = jar.add(
        Cookie::build(("refresh_token", refresh_token))
            .http_only(true)
            .secure(true) // Should be true in production
            .path("/")
            .max_age(
                Duration::seconds(config.jwt_refresh_exp)
                    .to_std()
                    .unwrap()
                    .try_into()
                    .unwrap(),
            )
            .build(),
    );

    Ok((
        jar,
        Json(AuthResponse {
            user: UserResponse::from(user),
            access_token,
        }),
    ))
}

pub async fn logout(
    Extension(pool): Extension<Pool<Postgres>>,
    jar: CookieJar,
) -> Result<impl IntoResponse> {
    if let Some(refresh_token) = jar.get("refresh_token") {
        sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW() WHERE token = $1")
            .bind(refresh_token.value())
            .execute(&pool)
            .await?;
    }

    let jar = jar.remove(Cookie::from("refresh_token"));
    Ok((jar, axum::http::StatusCode::OK))
}

pub async fn refresh(
    Extension(pool): Extension<Pool<Postgres>>,
    Extension(config): Extension<Config>,
    jar: CookieJar,
) -> Result<impl IntoResponse> {
    let refresh_token = jar
        .get("refresh_token")
        .map(|c| c.value().to_string())
        .ok_or_else(|| AppError::Auth("Missing refresh token".to_string()))?;

    let token_record = sqlx::query_as::<_, (Uuid, DateTime<Utc>, Option<DateTime<Utc>>)>(
        r#"
        SELECT user_id, expires_at, revoked_at 
        FROM refresh_tokens 
        WHERE token = $1
        "#,
    )
    .bind(&refresh_token)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::Auth("Invalid refresh token".to_string()))?;

    let (user_id, expires_at, revoked_at) = token_record;

    if revoked_at.is_some() || expires_at < Utc::now() {
        return Err(AppError::Auth(
            "Refresh token expired or revoked".to_string(),
        ));
    }

    sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW() WHERE token = $1")
        .bind(&refresh_token)
        .execute(&pool)
        .await?;

    let new_refresh_token = Uuid::new_v4().to_string();
    let expires_at = Utc::now() + Duration::seconds(config.jwt_refresh_exp);

    sqlx::query("INSERT INTO refresh_tokens (user_id, token, expires_at) VALUES ($1, $2, $3)")
        .bind(user_id)
        .bind(&new_refresh_token)
        .bind(expires_at)
        .execute(&pool)
        .await?;

    let access_token = create_jwt(user_id, &config.jwt_secret, config.jwt_access_exp)?;

    let jar = jar.add(
        Cookie::build(("refresh_token", new_refresh_token))
            .http_only(true)
            .secure(true)
            .path("/")
            .max_age(
                Duration::seconds(config.jwt_refresh_exp)
                    .to_std()
                    .unwrap()
                    .try_into()
                    .unwrap(),
            )
            .build(),
    );

    Ok((jar, Json(json!({ "access_token": access_token }))))
}
