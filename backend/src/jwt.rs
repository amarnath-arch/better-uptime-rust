use std::env;

use chrono::{Duration, Utc};
use dotenvy::dotenv;
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub id: String, // user id
    pub exp: usize, // expiry timestamp
}

pub fn create_jwt(user_id: &str) -> Result<String, jsonwebtoken::errors::Error> {
    dotenv().ok();
    let secret = env::var("JWT_SECRET").unwrap_or_else(|_| "secret_key_not_found".to_string());

    let jwt_secret_bytes = secret.as_bytes();

    let claims = Claims {
        id: user_id.to_string(),
        exp: (Utc::now() + Duration::hours(24)).timestamp() as usize,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret_bytes),
    )
}

pub fn verify_jwt(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    dotenv().ok();
    let secret = env::var("JWT_SECRET").unwrap_or_else(|_| "secret_key_not_found".to_string());

    let jwt_secret_bytes = secret.as_bytes();

    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(jwt_secret_bytes),
        &Validation::default(),
    )?;

    Ok(data.claims)
}
