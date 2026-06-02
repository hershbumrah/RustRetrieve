use axum::{
    extract::State,
    Json,
};

use serde::{Deserialize, Serialize};

use uuid::Uuid;

use crate::{models::document::Document, state::AppState,};

#[derive(Deserialize)]
pub struct CreateDocumentRequest {
    filename: String,
    content_hash: String,
}

#[derive(Serialize)]
pub struct CreateDocumentResponse {
    document: Document,
}

pub async fn create_document(State(state): State<AppState>, Json(payload):Json<CreateDocumentRequest>,) -> Json<CreateDocumentResponse> {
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
    .bind(Uuid::new_v4())
    .bind(payload.filename)
    .bind(payload.content_hash)
    .fetch_one(&state.db)
    .await
    .expect("Failed to create document");

    Json(CreateDocumentResponse {
        document,
    })
}