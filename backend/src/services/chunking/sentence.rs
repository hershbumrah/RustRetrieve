use super::strategy::ChunkingStrategy;

pub struct SentenceChunker;

impl ChunkingStrategy for SentenceChunker {
    fn chunk(
        &self,
        text: &str,
    ) -> Vec<String> {

        text
            .split('.')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect()
    }
}