use tantivy::Index;
use tantivy::schema::*;
use tempfile::TempDir;
mod indexing;
mod retrieving;

use indexing::index_text;
use retrieving::{TextOutput, retrieve_texts};

#[derive(Clone, Copy)]
pub struct TextFields {
    id: Field,
    title: Field,
    body: Field,
}

#[derive(Clone)]
pub struct TextInput {
    pub title: String,
    pub body: String,
}

fn build_schema() -> (Schema, TextFields) {
    let mut builder = Schema::builder();

    let fields = TextFields {
        id: builder.add_u64_field("id", INDEXED | STORED),
        title: builder.add_text_field("title", TEXT | STORED),
        body: builder.add_text_field("body", TEXT),
    };

    (builder.build(), fields)
}

fn main() -> tantivy::Result<()> {
    let texts: Vec<TextInput> = vec![
        TextInput {
            title: String::from("The Old Man and the Sea"),
            body: String::from(
                "He was an old man who fished alone in a skiff in the Gulf Stream and he had gone \
                eighty-four days now without taking a fish.",
            ),
        },
        TextInput {
            title: String::from("Of Mice and Men"),
            body: String::from(
                "A few miles south of Soledad, the Salinas River drops in close to the hillside \
                bank and runs deep and green. The water is warm too, for it has slipped twinkling \
                over the yellow sands in the sunlight before reaching the narrow pool. On one \
                side of the river the golden foothill slopes curve up to the strong and rocky \
                Gabilan Mountains, but on the valley side the water is lined with trees—willows \
                fresh and green with every spring, carrying in their lower leaf junctures the \
                debris of the winter’s flooding; and sycamores with mottled, white, recumbent \
                limbs and branches that arch over the pool",
            ),
        },
        TextInput {
            title: String::from("The Modern Prometheus"),
            body: String::from(
                "You will rejoice to hear that no disaster has accompanied the commencement of an \
                enterprise which you have regarded with such evil forebodings.  I arrived here \
                yesterday, and my first task is to assure my dear sister of my welfare and \
                increasing confidence in the success of my undertaking.",
            ),
        },
    ];

    let index_path = TempDir::new()?;
    let (schema, fields) = build_schema();

    let index = Index::create_in_dir(&index_path, schema.clone())?;

    index_text(&index, &fields, &texts)?;

    println!("Index complete");

    let retrieve: Vec<TextOutput> = retrieve_texts(&index, &fields, &texts, "sea whale")?;

    for result in retrieve {
        println!(
            "ID: {}, Score: {}\n{}\n{}",
            result.id, result.score, result.title, result.body
        );
    }

    Ok(())
}
