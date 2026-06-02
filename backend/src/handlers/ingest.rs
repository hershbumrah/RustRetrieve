use axum::{
    extract::State,
    Json,
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    models::{
        chunk::Chunk,
        document::Document,
    },
    services::chunking::factory::{
        ChunkingFactory,
        ChunkingType,
    },
    state::AppState,
};

#[derive(Deserialize)]
pub struct IngestRequest {
    filename: String,
    content: String,
    chunking_type: ChunkingType,
}

#[derive(Serialize)]
pub struct IngestResponse {
    document: Document,
    chunks: Vec<Chunk>,
}

pub async fn ingest_text(
    State(state): State<AppState>,
    Json(payload): Json<IngestRequest>,
) -> Json<IngestResponse> {
    let document_id = Uuid::new_v4();
    let content_hash = format!("hash-placeholder-{}", document_id);

    let document = sqlx::query_as::<_, Document>(
        r#"
        INSERT INTO documents (
            id,
            filename,
            content_hash
        )
        VALUES ($1, $2, $3)
        RETURNING *
        "#
    )
    .bind(document_id)
    .bind(payload.filename)
    .bind(content_hash)
    .fetch_one(&state.db)
    .await
    .expect("Failed to insert document");

    let chunker = ChunkingFactory::create(payload.chunking_type);
    let raw_chunks = chunker.chunk(&payload.content);

    let mut chunks = Vec::new();

    for (index, chunk_content) in raw_chunks.into_iter().enumerate() {
        let embedding = state
            .embedding_provider
            .embed(&chunk_content)
            .await;

        let embedding_literal = format!(
            "[{}]",
            embedding
                .iter()
                .map(|value| value.to_string())
                .collect::<Vec<String>>()
                .join(",")
        );

        let chunk = sqlx::query_as::<_, Chunk>(
            r#"
            INSERT INTO chunks (
                id,
                document_id,
                chunk_index,
                content,
                embedding
            )
            VALUES ($1, $2, $3, $4, $5::vector)
            RETURNING id, document_id, chunk_index, content, created_at
            "#
        )
        .bind(Uuid::new_v4())
        .bind(document.id)
        .bind(index as i32)
        .bind(chunk_content)
        .bind(embedding_literal)
        .fetch_one(&state.db)
        .await
        .expect("Failed to insert chunk");

        chunks.push(chunk);
    }

    Json(IngestResponse {
        document,
        chunks,
    })
}