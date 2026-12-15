use tantivy::Index;
use tantivy::TantivyError;
use tantivy::schema::*;
use tempfile::TempDir;
mod chunking;
mod indexing;
mod retrieving;

use chunking::{Chunk, create_chunks};
use indexing::index_chunks;
use retrieving::{TextOutput, retrieve_texts};
use std::fs;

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

fn main() -> tantivy::Result<()> {
    let index_path = TempDir::new()?;
    let (schema, fields) = build_schema();
    let index = Index::create_in_dir(&index_path, schema.clone())?;

    let path = "src/RAG/corpus/big.txt";
    let text = fs::read_to_string(path).expect("Cannot read the file");
    let data: TextData = TextData {
        id: 1,
        title: path.to_string(),
        body: text,
        chunks: Vec::new(),
    };

    let mut global: Vec<TextData> = vec![data];

    for text in &mut global {
        let chunks: Vec<Chunk> =
            create_chunks(text).map_err(|e| TantivyError::InvalidArgument(e.to_string()))?;

        index_chunks(&index, &fields, &chunks)?;
        text.chunks = chunks.clone();
        println!("indexed {} chunks", chunks.len());
    }

    let retrieve: Vec<TextOutput> =
        retrieve_texts(&index, &fields, &global, "Quelle est la hauteur du phare ?")?;

    for result in retrieve {
        println!(
            "ID: {}, Score: {}\n{}\n{}\n{}\n",
            result.id, result.score, result.title, result.body, result.offset
        );
    }

    Ok(())
}
