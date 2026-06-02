use sqlx::PgPool;
use std::sync::Arc;
use crate::services::embeddings::provider::EmbeddingProvider;

#[derive(Clone)]
pub struct AppState {
    pub app_name: String,
    pub db: PgPool,
    pub embedding_provider: Arc<dyn EmbeddingProvider>,
}