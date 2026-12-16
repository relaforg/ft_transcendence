use crate::TextData;
use text_splitter::{ChunkConfig, TextSplitter};

type Res<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Clone)]
pub struct Chunk {
    pub id: u64,
    pub doc_id: u64,
    pub offset: u64,
    pub title: String,
    pub body: String,
}

pub fn create_chunks(text: &TextData) -> Res<Vec<Chunk>> {
    let config = ChunkConfig::new(1400).with_overlap(200)?;
    let splitter = TextSplitter::new(config);

    let chunks = splitter
        .chunk_indices(&text.body)
        .enumerate()
        .map(|(i, (offset, chunk))| Chunk {
            id: i as u64,
            doc_id: text.id,
            offset: offset as u64,
            title: text.title.clone(),
            body: chunk.to_string(),
        })
        .collect();

    Ok(chunks)
}
