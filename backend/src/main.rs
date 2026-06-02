use dotenvy::dotenv;
use sqlx::postgres::PgPoolOptions;
use std::env;
use std::sync::Arc;

use tower_http::trace::TraceLayer;
use tracing::info;

mod state;
mod routes;
mod handlers;
mod models;
mod services;

use routes::create_router;
use state::AppState;
use services::embeddings::lmstudio::LmStudioEmbeddingProvider;

use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    dotenv().ok();
    tracing_subscriber::fmt::init();

    //DB config
    let db_url = env::var("DATABASE_URL").expect("No database URL provided");
    let db = PgPoolOptions::new().max_connections(5).connect(&db_url).await.expect("Failed to connect to Postgres");
    //configure embedding provider
let embedding_prov = Arc::new(LmStudioEmbeddingProvider::new(env::var("EMBEDDING_BASE_URL").expect("Embedding base url must be set"), env::var("EMBEDDING_MODEL").expect("Embedding model must be set"),));

    //configure app state
    let state = AppState {
        app_name: env::var("APP_NAME").expect("App Name must be set"),
        db,
        embedding_provider: embedding_prov,
    };

    //building app routes
    let application = create_router().with_state(state).layer(TraceLayer::new_for_http());

    //server address
    let address = SocketAddr::from(([127, 0, 0, 1], 3000));
    info!("RustRetrieve running on http://{}", address);
    
    //starting server
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .unwrap();

    axum::serve(listener, application)
        .await
        .unwrap();
}

