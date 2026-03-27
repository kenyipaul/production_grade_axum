use axum::Extension;
use axum::{async_trait, extract::FromRequestParts, http::request::Parts, RequestPartsExt};
use axum_extra::extract::cookie::CookieJar;
use sqlx::{Pool, Postgres};

use crate::config::Config;
use crate::error::AppError;
use crate::models::user::User;
use crate::utils::jwt::decode_jwt;

pub struct AuthenticatedUser(pub User);

#[async_trait]
impl<S> FromRequestParts<S> for AuthenticatedUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let Extension(config) = parts
            .extract::<Extension<Config>>()
            .await
            .map_err(|_| AppError::Internal(anyhow::anyhow!("Config extension missing")))?;

        let Extension(pool) = parts
            .extract::<Extension<Pool<Postgres>>>()
            .await
            .map_err(|_| AppError::Internal(anyhow::anyhow!("Database extension missing")))?;

        // Check Authorization header first
        let auth_header = parts
            .headers
            .get("Authorization")
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "));

        let token = if let Some(t) = auth_header {
            t.to_string()
        } else {
            // Check cookie
            let cookies = CookieJar::from_headers(&parts.headers);
            cookies
                .get("access_token")
                .map(|c| c.value().to_string())
                .ok_or_else(|| AppError::Auth("Missing authentication token".to_string()))?
        };

        let claims = decode_jwt(&token, &config.jwt_secret)?;

        let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
            .bind(claims.sub)
            .fetch_optional(&pool)
            .await
            .map_err(AppError::Database)?
            .ok_or_else(|| AppError::Auth("User not found".to_string()))?;

        if !user.is_verified {
            return Err(AppError::Forbidden("Email not verified".to_string()));
        }

        Ok(AuthenticatedUser(user))
    }
}
