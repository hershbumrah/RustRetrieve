pub trait ChunkingStrategy: Send + Sync {
    fn chunk(&self, text: &str,) -> Vec<String>;
}