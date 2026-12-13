use crate::missing_symbols_count;
use crate::tally_by_extension;
use crate::value_counts;
use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use shared::EdgeKind;
use shared::FileRecord;
use shared::Language;
use std::collections::BTreeMap;
use store_connection::Database;
use store_kit::StoreError;
use store_query::query_mapped;
use store_query::text_eq;
use store_row::file_record_from_row;
use store_types::GraphCounts;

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

/// The text after the last `.` of `path`'s final component, ASCII-lowercased, with no leading dot (`rs`). `None`
/// when the name has no `.`, when its only `.` is the leading one (`.env`), or when it ends in a `.` (`foo.`).
pub fn extension_key(path: &str) -> Option<String> {
    let name = path.rsplit('/').next().unwrap_or(path);
    match name.rfind('.') {
        Some(0) | None => None,
        Some(dot) if dot + 1 == name.len() => None,
        Some(dot) => Some(name[dot + 1..].to_ascii_lowercase()),
    }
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

/// The errors-entry code that marks a file read only by the fallback walker. No shared constant names extraction
/// codes; the writers use the same literal.
const FALLBACK_ONLY: &str = "fallback_only";

/// A file whose errors hold a `fallback_only` entry, that `::shared::missing_symbols` does not mark and that
/// `is_no_extractor` does not mark. Extract's `build_file_record` (crates/extract-base/src/build_file_record.rs),
/// which index calls for each file it extracts, stores the entry at `Severity::Warning` on a file the fallback walker
/// read. There is no node-count condition: a fallback-walked file keeps the
/// nodes the walker found (crates/extract/src/walker_fallback.rs). The two exclusions keep this rule disjoint from
/// `failed_parse_count` and `no_extractor_count`, so a file is counted once whichever count it falls under (SPEC
/// rule 46).
pub fn is_fallback_only(file: &::shared::FileRecord) -> bool {
    file.errors.as_deref().unwrap_or_default().iter().any(|error| error.code.as_deref() == Some(FALLBACK_ONLY))
        && ::shared::missing_symbols(file).is_none()
        && !is_no_extractor(file)
}

/// A file with no nodes whose errors hold a `no_extractor` entry and that `::shared::missing_symbols` does not mark.
/// The writer is index's `kernel_error_entry` (crates/index/src/index/kernel_error_entry.rs:28-32): extraction's
/// `KernelError::NotMarkup` becomes a `no_extractor` entry at `Severity::Warning`, stored through `extract_one_with`
/// with no nodes. The `missing_symbols` clause keeps this rule disjoint from `failed_parse_count`, which counts the
/// files `missing_symbols` marks, so a file is counted once whichever of the two counts it falls under.
pub fn is_no_extractor(file: &::shared::FileRecord) -> bool {
    file.node_count == 0
        && file.errors.as_deref().unwrap_or_default().iter().any(|error| error.code.as_deref() == Some("no_extractor"))
        && ::shared::missing_symbols(file).is_none()
}
