use super::strategy::ChunkingStrategy;

pub struct FixedSizeChunker {
    pub max_chars: usize,
}

impl ChunkingStrategy for FixedSizeChunker {
    fn chunk(&self, text: &str,) -> Vec<String> {
        text.as_bytes()
            .chunks(self.max_chars)
            .map(|chunk| {
                String::from_utf8_lossy(chunk)
                    .to_string()
            })
            .collect()
    }
}