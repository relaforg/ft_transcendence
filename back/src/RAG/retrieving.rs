use crate::{Chunk, TextData, TextFields};
use tantivy::TantivyDocument;
use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::Value;
use tantivy::{Index, ReloadPolicy};

#[derive(Clone)]
struct RetriveScores {
    id: u64,
    doc_id: u64,
    score: f32,
}

#[derive(Clone)]
pub struct TextOutput {
    pub title: String,
    pub body: String,
    pub id: u64,
    pub score: f32,
    pub offset: u64,
}

fn get_texts_scores(
    index: &Index,
    fields: &TextFields,
    query: &str,
) -> tantivy::Result<Vec<RetriveScores>> {
    let reader = index
        .reader_builder()
        .reload_policy(ReloadPolicy::OnCommitWithDelay)
        .try_into()?;
    let searcher = reader.searcher();
    let query_parser = QueryParser::for_index(index, vec![fields.title, fields.body]);
    let query = query_parser.parse_query(query)?;

    let mut res: Vec<RetriveScores> = Vec::new();

    let top_docs = searcher.search(&query, &TopDocs::with_limit(10).order_by_score())?;

    for (score, doc_address) in top_docs {
        let retrieved_doc = searcher.doc::<TantivyDocument>(doc_address)?;
        let id_value = retrieved_doc.get_first(fields.id).and_then(|v| v.as_u64());
        let id_doc_value = retrieved_doc
            .get_first(fields.doc_id)
            .and_then(|v| v.as_u64());

        res.push(RetriveScores {
            id: id_value.expect("Document found without an ID"),
            doc_id: id_doc_value.expect("Document found without an doc_ID"),
            score,
        });
    }
    Ok(res)
}

pub fn retrieve_texts(
    index: &Index,
    fields: &TextFields,
    global: &[TextData],
    query: &str,
) -> tantivy::Result<Vec<TextOutput>> {
    let scores: Vec<RetriveScores> = get_texts_scores(index, fields, query)?;
    let mut res: Vec<TextOutput> = Vec::new();

    for RetriveScores { id, doc_id, score } in scores {
        let text = global
            .iter()
            .find(|text| text.id == doc_id)
            .expect("TextData not found")
            .clone();
        let chunk: Chunk = text
            .chunks
            .iter()
            .find(|chunk| chunk.id == id)
            .expect("chunk not found")
            .clone();
        res.push(TextOutput {
            title: chunk.title,
            body: chunk.body,
            id: chunk.id,
            offset: chunk.offset,
            score,
        });
    }

    Ok(res)
}
