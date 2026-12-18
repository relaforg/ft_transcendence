use crate::{Chunk, TextFields, Rag};
use tantivy::{ IndexWriter, doc};

pub fn index_chunks(rag: &Rag, fields: &TextFields, chunks: &[Chunk]) -> tantivy::Result<()> {
    let mut index_writer: IndexWriter = rag.ttv_index.writer(50_000_000)?;

    for (i, text) in chunks.iter().enumerate() {
        index_writer.add_document(doc!(
        fields.id => i as u64,
        fields.doc_id => text.doc_id,
        fields.body => text.body
        ))?;
    }
    index_writer.commit()?;
    Ok(())
}
