use super::{
    fixed_size::FixedSizeChunker,
    strategy::ChunkingStrategy,
    sentence::SentenceChunker,
};
use serde::{Deserialize,};

#[derive(Deserialize)]
pub enum ChunkingType {
    #[serde(rename = "fixed")]
    FixedSize,

    #[serde(rename = "sentence")]
    Sentence,
}

pub struct ChunkingFactory;

impl ChunkingFactory {
    pub fn create(
        chunking_type: ChunkingType,
    ) -> Box<dyn ChunkingStrategy + Send + Sync> {

        match chunking_type {
            ChunkingType::FixedSize => {
                Box::new(
                    FixedSizeChunker {
                        max_chars: 500,
                    }
                )
            }

            ChunkingType::Sentence => {
                Box::new(
                    SentenceChunker
                )
            }
        }
    }
}
