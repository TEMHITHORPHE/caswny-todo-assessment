use crate::jwt::{JWTPayload, verify_jwt_token};
use axum::{
    extract::FromRequestParts,
    http::{StatusCode, header::AUTHORIZATION, request::Parts},
};

static BEARER_STRING: &str = "Bearer ";

#[derive(Clone, Debug)]
pub struct ValidateAuthToken(pub JWTPayload);

impl<S> FromRequestParts<S> for ValidateAuthToken
where
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(AUTHORIZATION)
            .ok_or(StatusCode::UNAUTHORIZED)?;

        let token_str = header.to_str().map_err(|_| StatusCode::BAD_REQUEST)?;

        // eprintln!("🚀 TOKEN: {}", token_str);

        if !token_str.starts_with(BEARER_STRING) {
            return Err(StatusCode::UNAUTHORIZED);
        }

        // eprintln!("🚀 VALID-TOKEN: {}", token_str);

        // strip "Bearer " prefix
        let token = &token_str[BEARER_STRING.len()..];

        let jwt = verify_jwt_token(token).map_err(|e| {
            eprintln!("🟥 TOKEN-VALIDATION-ERROR: {}", e);
            StatusCode::UNAUTHORIZED
        })?;

        eprintln!("🟩 VERIFIED-TOKEN:  user:{}", jwt.username);

        parts.extensions.insert(ValidateAuthToken(jwt.clone()));

        Ok(ValidateAuthToken(jwt))
    }
}

// pub trait FromRequestParts<S>: Sized {
//     type Rejection: IntoResponse;

//     // Required method
//     fn from_request_parts(
//         parts: &mut Parts,
//         state: &S,
//     ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send;
// }
