pub mod health;
pub mod echo;
pub mod db;
pub mod document;
pub mod ingest; 
use axum::Router;
use crate::state::AppState;

pub fn create_router() -> Router<AppState> {
    Router::new()
        .merge(health::router())
        .merge(echo::router())
        .merge(db::router())
        .merge(document::router())
        .merge(ingest::router())
}

