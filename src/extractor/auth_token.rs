
use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts, StatusCode},
};

use crate::jwt::{JWTPayload, verify_jwt_token};

#[derive(Clone)]
pub struct ValidateAuthToken(JWTPayload);

static BEARER_STRING: &str = "Bearer ";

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

        if !token_str.starts_with(BEARER_STRING) {
            return Err(StatusCode::UNAUTHORIZED);
        }

        // strip "Bearer " prefix
        let token = &token_str[BEARER_STRING.len()..];

        let jwt = verify_jwt_token(token).map_err(|_| StatusCode::UNAUTHORIZED)?;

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
