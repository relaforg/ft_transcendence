use axum::{Json, Router, http::StatusCode, response::IntoResponse, routing::get, serve};
use serde::Serialize;
use tokio::net::TcpListener;

type ApiResult<T> = Result<Json<T>, ApiError>;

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
        return (status, Json(ApiErrorBody { error: message })).into_response();
    }
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

async fn health() -> ApiResult<Health> {
    Ok(Json(Health { status: "healthy" }))
}

#[tokio::main]
async fn main() {
    let port = std::env::var("PORT").expect("PORT must be set");
    let app = Router::new().route("/health", get(health));
    let listener = TcpListener::bind(format!("0.0.0.0:{port}")).await.unwrap();
    serve(listener, app).await.unwrap();
}
