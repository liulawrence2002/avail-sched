use argon2::password_hash::{
    rand_core::OsRng as ArgonOsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
};
use argon2::Argon2;
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::dto::{AuthResponse, LoginRequest, RegisterRequest};
use crate::error::{ApiError, ApiResult};
use crate::model::misc::User;
use crate::repository::user_repo;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub iat: i64,
    pub exp: i64,
}

pub fn hash_password(password: &str) -> ApiResult<String> {
    let salt = SaltString::generate(&mut ArgonOsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| ApiError::Internal(anyhow::anyhow!("password hash failed: {e}")))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

pub fn issue_jwt(secret: &str, email: &str) -> ApiResult<String> {
    let now = Utc::now();
    let claims = Claims {
        sub: email.to_string(),
        iat: now.timestamp(),
        exp: (now + Duration::hours(24)).timestamp(),
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| ApiError::Internal(anyhow::anyhow!("jwt encode failed: {e}")))
}

pub fn decode_jwt(secret: &str, token: &str) -> Option<Claims> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .ok()
    .map(|data| data.claims)
}

fn validate_registration(req: &RegisterRequest) -> ApiResult<()> {
    if !req.email.contains('@') || req.email.trim().is_empty() {
        return Err(ApiError::Validation(
            "email must be a well-formed email address".into(),
        ));
    }
    if req.password.len() < 8 || req.password.len() > 100 {
        return Err(ApiError::Validation(
            "password size must be between 8 and 100".into(),
        ));
    }
    let name = req.display_name.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return Err(ApiError::Validation(
            "displayName size must be between 1 and 100".into(),
        ));
    }
    Ok(())
}

pub async fn register(
    pool: &SqlitePool,
    jwt_secret: &str,
    req: &RegisterRequest,
) -> ApiResult<AuthResponse> {
    validate_registration(req)?;
    let email = req.email.trim().to_lowercase();
    if user_repo::exists_by_email(pool, &email).await? {
        return Err(ApiError::Conflict("Email already registered".into()));
    }
    let mut user = User {
        email: email.clone(),
        password_hash: hash_password(&req.password)?,
        display_name: Some(req.display_name.trim().to_string()),
        ..Default::default()
    };
    user_repo::insert(pool, &mut user).await?;
    Ok(AuthResponse {
        token: issue_jwt(jwt_secret, &user.email)?,
        user_id: user.id,
        email: user.email,
        display_name: user.display_name.unwrap_or_default(),
    })
}

pub async fn login(
    pool: &SqlitePool,
    jwt_secret: &str,
    req: &LoginRequest,
) -> ApiResult<AuthResponse> {
    let user = user_repo::find_by_email(pool, req.email.trim())
        .await?
        .ok_or_else(|| ApiError::Validation("Invalid email or password".into()))?;
    if !verify_password(&req.password, &user.password_hash) {
        return Err(ApiError::Validation("Invalid email or password".into()));
    }
    Ok(AuthResponse {
        token: issue_jwt(jwt_secret, &user.email)?,
        user_id: user.id,
        email: user.email,
        display_name: user.display_name.unwrap_or_default(),
    })
}

pub async fn user_from_bearer(
    pool: &SqlitePool,
    jwt_secret: &str,
    authorization: Option<&str>,
) -> Option<User> {
    let token = authorization?.strip_prefix("Bearer ")?;
    let claims = decode_jwt(jwt_secret, token)?;
    user_repo::find_by_email(pool, &claims.sub)
        .await
        .ok()
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_hash_round_trips() {
        let hash = hash_password("correct horse battery staple").unwrap();
        assert!(verify_password("correct horse battery staple", &hash));
        assert!(!verify_password("wrong", &hash));
    }

    #[test]
    fn jwt_round_trips_and_rejects_tampering() {
        let token = issue_jwt("test-secret", "ada@example.com").unwrap();
        let claims = decode_jwt("test-secret", &token).expect("valid");
        assert_eq!(claims.sub, "ada@example.com");
        assert!(claims.exp > claims.iat);
        assert!(decode_jwt("other-secret", &token).is_none());
    }
}
