use crate::{TextFields, TextInput};
use tantivy::{Index, IndexWriter, doc};

pub fn index_text(
    index: &Index,
    fields: &TextFields,
    texts: &Vec<TextInput>,
) -> tantivy::Result<()> {
    let mut index_writer: IndexWriter = index.writer(50_000_000)?;

    for (i, text) in texts.iter().enumerate() {
        index_writer.add_document(doc!(
        fields.id => i as u64,
        fields.title => text.title,
        fields.body => text.body
        ))?;
    }
    index_writer.commit()?;
    Ok(())
}
