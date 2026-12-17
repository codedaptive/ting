use shared_model::{FileRecord, Language};
use source_model::hash_content;

pub fn tracked(path: &str) -> FileRecord {
    let text = "fn a() {}\n";
    FileRecord {
        path: path.into(),
        content_hash: hash_content(text),
        size: text.len() as u64,
        language: Language::Rust,
        modified_at: 0,
        indexed_at: 1,
        node_count: 1,
        errors: None,
        generated: Some(false),
    }
}
