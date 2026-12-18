use crate::{Chunk, Rag};
use fastembed::{TextEmbedding, similarity::cosine_similarity};

pub struct EmbeddedChunk {
    pub id: u64,
    pub doc_id: u64,
    pub embedding: Vec<f32>,
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn embed_chunks(
    model: &mut TextEmbedding,
    index: &mut Vec<EmbeddedChunk>,
    chunks: &[Chunk],
) -> Result<()> {
    for chunk in chunks {
        let embedding = model
            .embed(vec![format!("passage: {}", chunk.body)], None)?
            .pop()
            .ok_or("aucun embedding")?;

        index.push(EmbeddedChunk {
            id: chunk.id,
            doc_id: chunk.doc_id,
            embedding,
        });
    }
    Ok(())
}

// pub fn search<'a>(
//     model: &mut TextEmbedding,
//     index: &'a [EmbeddedChunk],
//     query: &str,
//     k: usize,
// ) -> Result<Vec<(f32, &'a EmbeddedChunk)>> {
//     let q = embed(model, format!("query: {query}"))?;

//     let mut results: Vec<_> = index
//         .iter()
//         .map(|c| (cosine_similarity(&q, &c.embedding), c))
//         .collect();

//     results.sort_by(|a, b| b.0.total_cmp(&a.0));
//     results.truncate(k);
//     Ok(results)
// }
