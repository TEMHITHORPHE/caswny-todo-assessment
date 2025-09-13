// All JWT operations are defined here.

use std::{env, sync::LazyLock};

use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode, errors::Error,
};
use serde::{Deserialize, Serialize};


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JWTPayload {
    pub id: i64,
    pub username: String,
    pub exp: i64,
}

pub type JWTToken = String;

// global lazy static
pub static SIGNING_KEY: LazyLock<EncodingKey> = LazyLock::new(|| {
    let secret = env::var("SIGNING_KEY").expect("JWT Signing Key Not Found In Env");
    EncodingKey::from_secret(secret.as_bytes())
});

// global lazy static
pub static VERYFYING_KEY: LazyLock<DecodingKey> = LazyLock::new(|| {
    let secret = env::var("VERIFYING_KEY").expect("JWT Verifying Key Not Found In Env");
    DecodingKey::from_secret(secret.as_bytes())
});

pub fn create_jwt_token(claims: &JWTPayload) -> Result<JWTToken, Error> {
    let token = encode::<JWTPayload>(&Header::new(Algorithm::HS512), claims, &SIGNING_KEY)?;
    Ok(token as JWTToken)
}

pub fn verify_jwt_token(token: &str) -> Result<JWTPayload, Error> {
    decode::<JWTPayload>(token, &VERYFYING_KEY, &Validation::new(Algorithm::HS512))
        .map(|data| data.claims)
}
