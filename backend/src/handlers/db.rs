use axum::{extract::State, Json,};
use serde::Serialize;
use crate::state::AppState;

#[derive(Serialize)]
pub struct DbHealthResponse {
    database: String,
}

pub async fn db_health(State(state): State<AppState>,) -> Json<DbHealthResponse> {
    let row: (i64,) = sqlx::query_as("SELECT 1").fetch_one(&state.db).await.expect("Database health check failed");

    Json(DbHealthResponse { database: format!("connected: {}", row.0),
    })
}