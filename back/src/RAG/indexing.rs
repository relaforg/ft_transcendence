use crate::{Chunk, TextFields};
use tantivy::{Index, IndexWriter, doc};

pub fn index_chunks(index: &Index, fields: &TextFields, chunks: &[Chunk]) -> tantivy::Result<()> {
    let mut index_writer: IndexWriter = index.writer(50_000_000)?;

    for (i, text) in chunks.iter().enumerate() {
        index_writer.add_document(doc!(
        fields.id => i as u64,
        fields.doc_id => text.doc_id,
        fields.title => text.title,
        fields.body => text.body
        ))?;
    }
    index_writer.commit()?;
    Ok(())
}
