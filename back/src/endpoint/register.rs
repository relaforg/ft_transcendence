use axum::{
    Json,
    extract::State,
    http::{StatusCode, header::SET_COOKIE},
    response::IntoResponse,
};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, SqlErr::UniqueConstraintViolation};
use serde::Deserialize;

use crate::{
    ApiError, ApiErrorBody, ApiState,
    auth::{
        hash::hash,
        session::{UserDto, create_session},
    },
    entities::users,
};

#[derive(utoipa::ToSchema, Deserialize)]
pub struct Register {
    email: String,
    name: String,
    password: String,
}

#[utoipa::path(
    post,
    request_body = Register,
    path = "/auth/register",
    responses(
        (status = CREATED, body = UserDto, headers(("set-cookie" = String))),
        (status = CONFLICT, body = ApiErrorBody),
        (status = BAD_REQUEST, body = ApiErrorBody),
        (status = INTERNAL_SERVER_ERROR, body = ApiErrorBody)
    ),
    tag = "auth")]
pub async fn register(
    State(state): State<ApiState>,
    Json(body): Json<Register>,
) -> Result<impl IntoResponse, ApiError> {
    let email = body.email.trim().to_lowercase();
    let name = body.name.trim();
    let password = body.password;

    if email.is_empty() || name.is_empty() {
        return Err(ApiError::BadRequest);
    }
    if !(12..=128).contains(&password.chars().count()) {
        return Err(ApiError::BadRequest);
    }

    let password_hash = tokio::task::spawn_blocking(move || hash(&password)).await??;
    let user = users::ActiveModel {
        password_hash: Set(password_hash),
        email: Set(email.into()),
        name: Set(name.into()),
        ..Default::default()
    };
    let (id, name, email) = match user.insert(&state.db).await {
        Ok(users::Model {
            id, name, email, ..
        }) => (id, name, email),
        Err(e) if matches!(e.sql_err(), Some(UniqueConstraintViolation(_))) => {
            return Err(ApiError::EmailTaken);
        }
        Err(e) => return Err(e.into()),
    };
    let cookie = create_session(&state.db, id).await?;

    Ok((
        StatusCode::CREATED,
        [(SET_COOKIE, cookie.to_string())],
        Json(UserDto {
            id,
            name: name.to_string(),
            email: email.to_string(),
        }),
    ))
}
