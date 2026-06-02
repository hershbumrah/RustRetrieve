use axum::{
    routing::post,
    Router,
};

use crate::{handlers::echo::echo_msg, state::AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/echo", post(echo_msg))
}