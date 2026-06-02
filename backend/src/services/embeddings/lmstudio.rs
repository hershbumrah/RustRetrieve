use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use super::provider::EmbeddingProvider;

#[derive(Deserialize)]
struct EmbeddingResponse {
    data: Vec<EmbeddingData>,
}

#[derive(Deserialize)]
struct EmbeddingData {
    embedding: Vec<f32>,
}

pub struct LmStudioEmbeddingProvider {
    pub base_url: String,
    pub model: String,
}

#[derive(Serialize)]
struct EmbeddingRequest {
    model: String,
    input: String,
}

impl LmStudioEmbeddingProvider {
    pub fn new(
        base_url: String,
        model: String,
    ) -> Self {
        Self {
            base_url,
            model,
        }
    }
}

#[async_trait]
impl EmbeddingProvider for LmStudioEmbeddingProvider {
    async fn embed(
    &self,
    text: &str,
) -> Vec<f32> {
    let client = reqwest::Client::new();

    let url = format!("{}/embeddings", self.base_url);

    let request = EmbeddingRequest {
        model: self.model.clone(),
        input: text.to_string(),
    };

    let response = client
        .post(url)
        .json(&request)
        .send()
        .await
        .expect("Failed to call LM Studio embeddings API")
        .json::<EmbeddingResponse>()
        .await
        .expect("Failed to parse LM Studio embeddings response");

    response
        .data
        .first()
        .expect("LM Studio returned no embedding data")
        .embedding
        .clone()
    }
}