use axum::{
    extract::State,
    http::{HeaderMap, StatusCode, header::SET_COOKIE},
    response::IntoResponse,
};

use crate::{
    ApiError, ApiState,
    auth::session::{hash_token, read_token, removal_cookie},
    entities::sessions,
};

#[utoipa::path(
    post,
    path = "/auth/logout",
    tag = "auth",
    responses(
        (status = NO_CONTENT)
    )
)]
pub async fn logout(
    State(state): State<ApiState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    let hash = read_token(&headers).and_then(|token| hash_token(&token));

    if let Some(hash) = hash {
        sessions::Entity::delete_by_token_hash(hash)
            .exec(&state.db)
            .await?;
    }

    let cookie = removal_cookie();
    Ok((
        StatusCode::NO_CONTENT,
        [(SET_COOKIE, cookie.to_string())],
        (),
    ))
}
