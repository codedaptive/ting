use crate::is_fallback_only;
use crate::is_no_extractor;
use crate::tally_by_extension;
use crate::value_counts;
use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared::FileRecord;
use shared::NodeKind;
use std::collections::BTreeMap;
use store_connection::Database;
use store_kit::StoreError;
use store_query::query_mapped;
use store_row::file_record_from_row;

/// The errors-entry code that marks a file over the size limit. No shared constant names extraction codes; the
/// writer uses the same literal.
const SIZE_EXCEEDED: &str = "size_exceeded";

/// A file with no nodes whose errors hold a `size_exceeded` entry, that `::shared::missing_symbols` does not mark and
/// that neither `is_no_extractor` nor `is_fallback_only` marks. The writer is source-files'
/// `size_exceeded_error` (crates/source-files/src/limits/size_exceeded_error.rs): the entry is stored at
/// `Severity::Warning` on a file kept with no nodes. The three exclusions keep this rule disjoint from
/// `failed_parse_count`, `no_extractor_count` and `fallback_only_count`, so a file is counted once whichever count it
/// falls under (SPEC rule 46).
pub fn is_size_exceeded(file: &::shared::FileRecord) -> bool {
    file.node_count == 0
        && file.errors.as_deref().unwrap_or_default().iter().any(|error| error.code.as_deref() == Some(SIZE_EXCEEDED))
        && ::shared::missing_symbols(file).is_none()
        && !is_no_extractor(file)
        && !is_fallback_only(file)
}

/// Adds each of `from`'s counts to `into`'s count under the same key, inserting keys `into` lacks.
pub fn merge_extension_counts(into: &mut BTreeMap<String, usize>, from: BTreeMap<String, usize>) {
    for (key, count) in from {
        *into.entry(key).or_insert(0) += count;
    }
}

/// Of the `files` rows in `store`'s own file that match `paths` (every row for `None`), how many
/// `::shared::missing_symbols` marks. Reads this store's file, never routing through `Store::layer`.
pub fn missing_symbols_count(store: &Database, paths: Option<StoragePredicate>) -> Result<usize, StoreError> {
    let predicate = match paths {
        Some(paths) => StoragePredicate::And(vec![candidates(), paths]),
        None => candidates(),
    };
    let rows = store.rows();
    let files = query_mapped(rows.as_ref(), "files", Some(&predicate), &[], None, file_record_from_row)?;
    Ok(files.iter().filter(|file| ::shared::missing_symbols(file).is_some()).count())
}

/// `files.node_count = 0 OR files.errors IS NOT NULL`: every row the rule can mark.
fn candidates() -> StoragePredicate {
    StoragePredicate::Or(vec![
        StoragePredicate::Eq(Column::new("files", "node_count"), TypedValue::Int(0)),
        StoragePredicate::IsNotNull(Column::new("files", "errors")),
    ])
}

/// `no_extractor_count`: how many files are stored with no symbols because no extractor reads them.
pub fn no_extractor_count(db: &Database) -> Result<usize, StoreError> {
    Ok(no_extractor_rows(db, None)?.len())
}

/// `no_extractor_counts_by_extension`: the files `no_extractor_count` counts, by extension.
pub fn no_extractor_counts_by_extension(db: &Database) -> Result<BTreeMap<String, usize>, StoreError> {
    Ok(tally_by_extension(&no_extractor_rows(db, None)?))
}

/// Of the `files` rows in `store`'s own file that match `paths` (every row for `None`), those `is_no_extractor`
/// marks. Reads this store's file, never routing through `Store::layer`.
pub fn no_extractor_rows(store: &Database, paths: Option<StoragePredicate>) -> Result<Vec<FileRecord>, StoreError> {
    let mut clauses = vec![
        StoragePredicate::Eq(Column::new("files", "node_count"), TypedValue::Int(0)),
        StoragePredicate::IsNotNull(Column::new("files", "errors")),
    ];
    clauses.extend(paths);
    let rows = store.rows();
    let predicate = StoragePredicate::And(clauses);
    let mut files = query_mapped(rows.as_ref(), "files", Some(&predicate), &[], None, file_record_from_row)?;
    files.retain(is_no_extractor);
    Ok(files)
}

/// `node_kind_counts`: nodes per kind.
pub fn node_kind_counts(db: &Database) -> Result<Vec<(NodeKind, usize)>, StoreError> {
    value_counts(db.rows().as_ref(), "nodes", "kind", NodeKind::ALL, NodeKind::as_str)
}
