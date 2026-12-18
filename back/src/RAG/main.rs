use fastembed::TextInitOptions;
use std::collections::HashMap;
use std::fs;
use tantivy::Index;
use tantivy::TantivyError;
use tantivy::schema::*;
use tempfile::TempDir;
mod chunking;
mod embedding;
mod indexing;
mod retrieving;

use chunking::{Chunk, create_chunks};
use embedding::{EmbeddedChunk, embed_chunks};
use fastembed::{EmbeddingModel, TextEmbedding};
use indexing::index_chunks;
use retrieving::{TextOutput, retrieve_texts};

pub struct Rag {
    texts: HashMap<u64, TextData>,
    ttv_index: Index,
    emb_index: Vec<EmbeddedChunk>,
    emb_model: TextEmbedding,
}

#[derive(Clone, Copy)]
pub struct TextFields {
    id: Field,
    doc_id: Field,
    title: Field,
    body: Field,
}

#[derive(Clone)]
pub struct TextData {
    id: u64,
    title: String,
    body: String,
    chunks: Vec<Chunk>,
}

fn build_schema() -> (Schema, TextFields) {
    let mut builder = Schema::builder();

    let fields = TextFields {
        id: builder.add_u64_field("id", STORED),
        doc_id: builder.add_u64_field("doc_id", STORED),
        title: builder.add_text_field("title", TEXT),
        body: builder.add_text_field("body", TEXT),
    };

    (builder.build(), fields)
}

fn to_tantivy(e: impl std::fmt::Display) -> TantivyError {
    TantivyError::InvalidArgument(e.to_string())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let index_path = TempDir::new()?;
    let (schema, fields) = build_schema();
    let index: Index = Index::create_in_dir(&index_path, schema.clone())?;

    println!("Loading model");
    let mut model =
        TextEmbedding::try_new(TextInitOptions::new(EmbeddingModel::MultilingualE5Small))?;
    println!("Loaded");

    let mut emb_index: Vec<EmbeddedChunk> = Vec::new();

    let data: TextData = TextData {
        id: 1,
        title: "Resume".to_string(),
        body: fs::read_to_string("src/RAG/corpus/big.txt").expect("Cannot read the file"),
        chunks: Vec::new(),
    };

    let mut texts: HashMap<u64, TextData> = HashMap::new();

    texts.insert(data.id, data);

    let mut rag = Rag {
        ttv_index: index,
        texts: texts,
        emb_index: emb_index,
        emb_model: model,
    };

    for (_, text_data) in &mut rag.texts.iter() {
        let chunks: Vec<Chunk> = create_chunks(text_data)?;

        index_chunks(&rag, &fields, &chunks)?;
        embed_chunks(&mut rag.emb_model, &mut rag.emb_index, &chunks)?;
    }
    Ok(())
}

// fn main() -> tantivy::Result<()> {
//     let index_path = TempDir::new()?;
//     let (schema, fields) = build_schema();
//     let index = Index::create_in_dir(&index_path, schema.clone())?;

//     let path = "src/RAG/corpus/big.txt";
//     let text = fs::read_to_string(path).expect("Cannot read the file");
//     let data: TextData = TextData {
//         id: 1,
//         title: path.to_string(),
//         body: text,
//         chunks: Vec::new(),
//     };

//     let mut global: Vec<TextData> = vec![data];

//     println!("Loading model");
//  let mut model = TextEmbedding::try_new(TextInitOptions::new(EmbeddingModel::MultilingualE5Small))
//         .map_err(to_tantivy)?;
//     println!("Loaded");

//     let mut index_emb: Vec<EmbeddedChunk> = Vec::new();

//     for text in &mut global {
//         let chunks: Vec<Chunk> =
//             create_chunks(text)
//             .map_err(|e| TantivyError::InvalidArgument(e.to_string()))?;

//         index_chunks(&index, &fields, &chunks)?;

//         let embedded = embed_chunks(&mut model, &chunks)
//             .map_err(|e| TantivyError::InvalidArgument(e.to_string()))?;

//         index_emb.extend(embedded);
//         text.chunks = chunks.clone();
//         println!("indexed {} chunks", chunks.len());
//     }

//     let query = "Quelle est la hauteur du phare ?";

//     let retrieve: Vec<TextOutput> =
//         retrieve_texts(&index, &fields, &global, query)?;
//     for result in retrieve {
//         println!(
//             "ID: {}, Score: {}\n{}\n{}\n{}\n",
//             result.id, result.score, result.title, result.body, result.offset
//         );
//     }

//     println!("\n=== Embeddings ===");
//     for (score, found) in search(&mut model, &index_emb, query, 5).map_err(to_tantivy)? {
//         let chunk = global
//             .iter()
//             .filter(|doc| doc.id == found.doc_id)
//             .flat_map(|doc| &doc.chunks)
//             .find(|c| c.id == found.id);

//         if let Some(chunk) = chunk {
//             println!("Score: {score:.3}\n{}\n", chunk.body);
//         }
// }

//     Ok(())
// }
