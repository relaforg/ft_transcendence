use axum::Json;
use serde::Serialize;

use crate::ApiResult;

#[derive(Serialize)]
pub struct Health {
    status: &'static str,
}

pub async fn health() -> ApiResult<Health> {
    Ok(Json(Health { status: "healthy" }))
}
