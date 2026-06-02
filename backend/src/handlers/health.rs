use axum::{extract::State, Json,};
use serde::Serialize;
use crate::state::AppState;

#[derive(Serialize)]
pub struct HealthResponse {
    status: String,
    app_name: String,
}

pub async fn health_check(State(state): State<AppState>,) -> Json<HealthResponse>{
    Json(HealthResponse { status: "ok".to_string(), app_name: state.app_name})
}

