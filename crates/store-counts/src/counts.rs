use crate::missing_symbols_count;
use crate::value_counts;
use graph_data::health::is_fallback_only;
use graph_data::health::tally_by_extension;
use graph_data::GraphCounts;
use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use shared_model::EdgeKind;
use shared_model::FileRecord;
use shared_model::Language;
use std::collections::BTreeMap;
use store_connection::Database;
use store_kit::StoreError;
use store_query::query_mapped;
use store_query::text_eq;
use store_row::file_record_from_row;

/// `counts`: the index's row counts.
pub fn counts(db: &Database) -> Result<GraphCounts, StoreError> {
    let count = |table: &str| db.rows().count(table, None).map_err(StoreError::Kit);
    let pending = text_eq("unresolved_refs", "status", "pending");
    Ok(GraphCounts {
        nodes: count("nodes")?,
        edges: count("edges")?,
        files: count("files")?,
        pending_references: db.rows().count("unresolved_refs", Some(&pending)).map_err(StoreError::Kit)?,
    })
}

/// `edge_kind_counts`: edges per kind.
pub fn edge_kind_counts(db: &Database) -> Result<Vec<(EdgeKind, usize)>, StoreError> {
    value_counts(db.rows().as_ref(), "edges", "kind", EdgeKind::ALL, EdgeKind::as_str)
}

/// `failed_parse_count`: how many files failed to parse.
pub fn failed_parse_count(db: &Database) -> Result<usize, StoreError> {
    missing_symbols_count(db, None)
}

/// `fallback_only_count`: how many files were read only by the fallback walker.
pub fn fallback_only_count(db: &Database) -> Result<usize, StoreError> {
    Ok(fallback_only_rows(db, None)?.len())
}

/// `fallback_only_counts_by_extension`: the files `fallback_only_count` counts, by extension.
pub fn fallback_only_counts_by_extension(db: &Database) -> Result<BTreeMap<String, usize>, StoreError> {
    Ok(tally_by_extension(&fallback_only_rows(db, None)?))
}

/// Of the `files` rows in `store`'s own file that match `paths` (every row for `None`), those `is_fallback_only`
/// marks. Reads this store's file, never routing through `Store::layer`.
pub fn fallback_only_rows(store: &Database, paths: Option<StoragePredicate>) -> Result<Vec<FileRecord>, StoreError> {
    let mut clauses = vec![StoragePredicate::IsNotNull(Column::new("files", "errors"))];
    clauses.extend(paths);
    let rows = store.rows();
    let predicate = StoragePredicate::And(clauses);
    let mut files = query_mapped(rows.as_ref(), "files", Some(&predicate), &[], None, file_record_from_row)?;
    files.retain(is_fallback_only);
    Ok(files)
}

/// `file_language_counts`: files per language.
pub fn file_language_counts(db: &Database) -> Result<Vec<(Language, usize)>, StoreError> {
    value_counts(db.rows().as_ref(), "files", "language", Language::ALL, Language::as_str)
}
