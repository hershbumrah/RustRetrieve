use axum::{routing::get, Router,};
use crate::handlers::db::db_health;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/db/health", get(db_health))
}