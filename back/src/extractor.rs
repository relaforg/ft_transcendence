use axum::extract::FromRequestParts;

use crate::{ApiError, auth::session::UserDto};

pub struct AuthedUser(pub UserDto);

impl<S: Send + Sync> FromRequestParts<S> for AuthedUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<UserDto>()
            .cloned()
            .map(AuthedUser)
            .ok_or(ApiError::Unauthorized)
    }
}
