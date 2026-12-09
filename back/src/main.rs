use axum::{Json, http::StatusCode, response::IntoResponse, serve};
use serde::Serialize;
use tokio::net::TcpListener;
use utoipa_axum::{router::OpenApiRouter, routes};

mod endpoint;

type ApiResult<T> = Result<Json<T>, ApiError>;

#[allow(dead_code)]
enum ApiError {
    NotFound,
    Forbidden,
    Internal(String),
}

#[derive(Serialize)]
struct ApiErrorBody {
    error: &'static str,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            ApiError::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            ApiError::Forbidden => (StatusCode::FORBIDDEN, "forbidden"),
            ApiError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal_error"),
        };
        (status, Json(ApiErrorBody { error: message })).into_response()
    }
}

fn api() -> OpenApiRouter {
    OpenApiRouter::new().routes(routes!(endpoint::health::health))
}

#[tokio::main]
async fn main() {
    let port = std::env::var("PORT").expect("PORT must be set");
    let (router, _) = api().split_for_parts();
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
