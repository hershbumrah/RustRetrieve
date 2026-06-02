use axum::{
    routing::post,
    Router,
};

use crate::{
    handlers::ingest::ingest_text,
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/ingest", post(ingest_text))
}