use crate::value_counts;
use graph_data::health::is_no_extractor;
use graph_data::health::tally_by_extension;
use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::FileRecord;
use shared_model::NodeKind;
use std::collections::BTreeMap;
use store_connection::Database;
use store_kit::StoreError;
use store_query::query_mapped;
use store_row::file_record_from_row;

/// Adds each of `from`'s counts to `into`'s count under the same key, inserting keys `into` lacks.
pub fn merge_extension_counts(into: &mut BTreeMap<String, usize>, from: BTreeMap<String, usize>) {
    for (key, count) in from {
        *into.entry(key).or_insert(0) += count;
    }
}

/// Of the `files` rows in `store`'s own file that match `paths` (every row for `None`), how many
/// `::shared_model::missing_symbols` marks. Reads this store's file, never routing through `Store::layer`.
pub fn missing_symbols_count(store: &Database, paths: Option<StoragePredicate>) -> Result<usize, StoreError> {
    let predicate = match paths {
        Some(paths) => StoragePredicate::And(vec![candidates(), paths]),
        None => candidates(),
    };
    let rows = store.rows();
    let files = query_mapped(rows.as_ref(), "files", Some(&predicate), &[], None, file_record_from_row)?;
    Ok(files.iter().filter(|file| ::shared_model::missing_symbols(file).is_some()).count())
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
