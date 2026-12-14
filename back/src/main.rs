use axum::{Json, http::StatusCode, middleware, response::IntoResponse, serve};
use migration::MigratorTrait;
use sea_orm::{Database, DatabaseConnection};
use serde::Serialize;
use tokio::net::TcpListener;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::auth::session::session_middleware;

mod auth;
mod endpoint;
#[allow(unused_imports)]
mod entities;
mod extractor;

type ApiResult<T> = Result<Json<T>, ApiError>;

#[allow(dead_code)]
pub enum ApiError {
    NotFound,
    Forbidden,
    Unauthorized,
    InvalidCredentials,
    EmailTaken,
    BadRequest,
    Internal,
}

impl<E: std::error::Error> From<E> for ApiError {
    fn from(value: E) -> Self {
        eprintln!("{value}");
        ApiError::Internal
    }
}

#[derive(Serialize, utoipa::ToSchema)]
struct ApiErrorBody {
    error: &'static str,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            ApiError::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            ApiError::Forbidden => (StatusCode::FORBIDDEN, "forbidden"),
            ApiError::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "internal_error"),
            ApiError::InvalidCredentials => (StatusCode::UNAUTHORIZED, "invalid_credentials"),
            ApiError::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized"),
            ApiError::BadRequest => (StatusCode::BAD_REQUEST, "bad_request"),
            ApiError::EmailTaken => (StatusCode::CONFLICT, "email_taken"),
        };
        (status, Json(ApiErrorBody { error: message })).into_response()
    }
}

#[derive(Clone)]
struct ApiState {
    db: DatabaseConnection,
}

fn api() -> OpenApiRouter<ApiState> {
    OpenApiRouter::new()
        .routes(routes!(endpoint::health::health))
        .routes(routes!(endpoint::register::register))
        .routes(routes!(endpoint::login::login))
        .routes(routes!(endpoint::logout::logout))
        .routes(routes!(endpoint::me::me))
}

#[tokio::main]
async fn main() {
    let db_url = std::env::var("DATABASE_URL").expect("No DATABASE_URL given");
    let db = Database::connect(db_url)
        .await
        .expect("Cannot connect to the database");
    migration::Migrator::up(&db, None)
        .await
        .expect("Cannot perform migration");
    let port = std::env::var("PORT").expect("PORT must be set");
    let (router, _) = api().split_for_parts();
    let api_state = ApiState { db };
    let router = router
        .route_layer(middleware::from_fn_with_state(
            api_state.clone(),
            session_middleware,
        ))
        .with_state(api_state);
    let listener = TcpListener::bind(format!("0.0.0.0:{port}")).await.unwrap();
    serve(listener, router).await.unwrap();
}

#[test]
fn openapi_spec_is_up_to_date() {
    use std::fs::{read, write};
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/openapi.json");
    let (_, api) = api().split_for_parts();
    let generated = api.to_pretty_json().unwrap();
    if std::env::var_os("UPDATE_OPENAPI").is_some() {
        let _ = write(path, generated);
    } else {
        assert_eq!(read(path).unwrap(), generated.into_bytes());
    }
}
