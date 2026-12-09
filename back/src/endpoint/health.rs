use axum::Json;
use serde::Serialize;

use crate::ApiResult;

#[derive(utoipa::ToSchema, Serialize)]
pub struct Health {
    status: &'static str,
}

#[utoipa::path(get, path = "/health", responses((status = OK, body = Health)))]
pub async fn health() -> ApiResult<Health> {
    Ok(Json(Health { status: "healthy" }))
}
