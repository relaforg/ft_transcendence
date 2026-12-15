use text_splitter::{ChunkConfig, TextSplitter};
use tokenizers::Tokenizer;

type Res<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
use crate::TextData;

#[derive(Clone)]
pub struct Chunk {
    pub id: u64,
    pub doc_id: u64,
    pub offset: u64,
    pub title: String,
    pub body: String,
}

pub fn create_chunks(text: &TextData) -> Res<Vec<Chunk>> {
    let mut res: Vec<Chunk> = Vec::new();

    let tokenizer: Tokenizer = Tokenizer::from_pretrained("Qwen/Qwen3-Embedding-0.6B", None)?;
    let config: ChunkConfig<Tokenizer> = ChunkConfig::new(400)
        .with_overlap(50)?
        .with_sizer(tokenizer);
    let splitter = TextSplitter::new(config);

    for (i, (offset, chunk)) in splitter.chunk_indices(&text.body).enumerate() {
        res.push(Chunk {
            id: i as u64,
            doc_id: text.id,
            offset: offset as u64,
            title: text.title.clone(),
            body: chunk.to_string(),
        });
    }

    Ok(res)
}
