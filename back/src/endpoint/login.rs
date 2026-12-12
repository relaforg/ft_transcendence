use axum::{
    Json,
    extract::State,
    http::{StatusCode, header::SET_COOKIE},
    response::IntoResponse,
};
use serde::Deserialize;

use crate::{
    ApiError, ApiErrorBody, ApiState,
    auth::{
        hash::{DUMMY_HASH, verify},
        session::{UserDto, create_session},
    },
    entities::users,
};

#[derive(utoipa::ToSchema, Deserialize)]
pub struct Login {
    email: String,
    password: String,
}

#[utoipa::path(
    post,
    request_body = Login,
    path = "/auth/login",
    responses(
        (status = OK, body = UserDto, headers(("set-cookie" = String))),
        (status = UNAUTHORIZED, body = ApiErrorBody),
        (status = INTERNAL_SERVER_ERROR, body = ApiErrorBody)
    ),
    tag = "auth")]
pub async fn login(
    State(state): State<ApiState>,
    Json(body): Json<Login>,
) -> Result<impl IntoResponse, ApiError> {
    if !(12..=128).contains(&body.password.chars().count()) {
        return Err(ApiError::InvalidCredentials);
    }

    let user = users::Entity::find_by_email(body.email.trim().to_lowercase())
        .one(&state.db)
        .await?;
    let Some(user) = user else {
        let _ = tokio::task::spawn_blocking(move || verify("honeypot", DUMMY_HASH.as_str())).await;
        return Err(ApiError::InvalidCredentials);
    };
    let users::Model {
        id,
        password_hash,
        name,
        email,
        ..
    } = user;

    let ok = tokio::task::spawn_blocking(move || verify(&body.password, &password_hash)).await??;
    if !ok {
        return Err(ApiError::InvalidCredentials);
    }
    let cookie = create_session(&state.db, id).await?;
    Ok((
        StatusCode::OK,
        [(SET_COOKIE, cookie.to_string())],
        Json(UserDto { id, name, email }),
    ))
}
