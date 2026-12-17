#[path = "cases/append_partial_index_sign.rs"]
mod append_partial_index_sign;
#[path = "cases/size_exceeded_not_indexed_count.rs"]
mod size_exceeded_not_indexed_count;
#[path = "cases/sparse.rs"]
mod sparse;
#[path = "cases/stored_not_indexed_counts.rs"]
mod stored_not_indexed_counts;

fn issue(path: &str, code: &str) -> shared_model::FileRecord {
    let error = shared_model::ExtractionError {
        severity: shared_model::Severity::Warning,
        code: Some(code.into()),
        message: code.into(),
        line: None,
        column: None,
        file_path: None,
    };
    shared_model::FileRecord {
        errors: Some(vec![error]),
        ..graph_reader::contracts::rows::file(path, shared_model::Language::Unknown)
    }
}
