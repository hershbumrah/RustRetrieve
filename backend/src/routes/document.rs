use axum::{routing::post, Router,};
use crate::{handlers::document::create_document, state::AppState,};

pub fn router() -> Router<AppState> {
    Router::new().route("/documents", post(create_document))
}