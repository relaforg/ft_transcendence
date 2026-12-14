use axum::Json;

use crate::{ApiErrorBody, ApiResult, auth::session::UserDto, extractor::AuthedUser};

#[utoipa::path(
    get,
    path = "/me",
    responses(
        (status = OK, body = UserDto),
        (status = UNAUTHORIZED, body = ApiErrorBody),
    )
)]
pub async fn me(AuthedUser(user): AuthedUser) -> ApiResult<UserDto> {
    Ok(Json(user))
}
