use crate::extension_key;
use crate::is_size_exceeded;
use persistence_kit::Column;
use persistence_kit::RowStore;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared::FileRecord;
use shared::Language;
use shared::NodeKind;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use store_connection::Database;
use store_kit::StoreError;
use store_query::projected;
use store_query::query_mapped;
use store_query::text_column;
use store_query::text_eq;
use store_query::text_in_chunks;
use store_row::file_record_from_row;

/// `parsed_file_counts`: files and parsed files per language.
pub fn parsed_file_counts(db: &Database) -> Result<Vec<(Language, usize, usize)>, StoreError> {
    let rows = db.rows();
    let mut counts = Vec::new();
    for language in Language::ALL.iter().copied() {
        let in_language = text_eq("files", "language", language.as_str());
        let files = rows.count("files", Some(&in_language)).map_err(StoreError::Kit)?;
        if files == 0 {
            continue;
        }
        let node_count = Column::new("files", "node_count");
        let settled = StoragePredicate::And(vec![
            in_language.clone(),
            StoragePredicate::Gt(node_count.clone(), TypedValue::Int(1)),
        ]);
        let settled = rows.count("files", Some(&settled)).map_err(StoreError::Kit)?;
        let unsettled = StoragePredicate::And(vec![in_language, StoragePredicate::Lte(node_count, TypedValue::Int(1))]);
        let paths: Vec<String> = projected(rows.as_ref(), "files", &["path"], &unsettled)?
            .iter()
            .map(|row| text_column(row, "path").map(str::to_owned))
            .collect::<Result<_, _>>()?;
        counts.push((language, files, settled + files_with_symbols(rows.as_ref(), &paths)?));
    }
    counts.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
    Ok(counts)
}

/// How many of `paths` have a node whose kind is not `file`: one `nodes.file_path IN (...)` query per chunk, the
/// matched paths collected into a set so a file with many nodes counts once.
fn files_with_symbols(rows: &dyn RowStore, paths: &[String]) -> Result<usize, StoreError> {
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    let not_file =
        StoragePredicate::Neq(Column::new("nodes", "kind"), TypedValue::Text(NodeKind::File.as_str().to_string()));
    let mut found = BTreeSet::new();
    for chunk in text_in_chunks("nodes", "file_path", &paths) {
        let predicate = StoragePredicate::And(vec![chunk, not_file.clone()]);
        for row in projected(rows, "nodes", &["file_path"], &predicate)? {
            found.insert(text_column(&row, "file_path")?.to_owned());
        }
    }
    Ok(found.len())
}

/// `size_exceeded_paths`: the paths of the files stored with no symbols because they are over the size limit.
pub fn size_exceeded_paths(db: &Database) -> Result<Vec<String>, StoreError> {
    let mut paths: Vec<String> = size_exceeded_rows(db)?.into_iter().map(|file| file.path).collect();
    paths.sort();
    paths.dedup();
    Ok(paths)
}

/// The `files` rows in `store`'s own file that `is_size_exceeded` marks. Only candidate rows are decoded: the SQL
/// prefilter (`node_count = 0 AND errors IS NOT NULL`) drops no row the rule marks, since the rule needs no nodes and
/// a `size_exceeded` entry, and a NULL `errors` decodes with no entries. A row whose `errors` is `[]` or not a JSON
/// list passes the prefilter and decodes as no errors (`row/file_record_from_row.rs`), so the rule rejects it.
fn size_exceeded_rows(store: &Database) -> Result<Vec<FileRecord>, StoreError> {
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("files", "node_count"), TypedValue::Int(0)),
        StoragePredicate::IsNotNull(Column::new("files", "errors")),
    ]);
    let rows = store.rows();
    let mut files = query_mapped(rows.as_ref(), "files", Some(&predicate), &[], None, file_record_from_row)?;
    files.retain(is_size_exceeded);
    Ok(files)
}

/// Each file's `extension_key`, counted; a file with no key is left out, so no entry is ever 0.
pub fn tally_by_extension<'a>(files: impl IntoIterator<Item = &'a FileRecord>) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for key in files.into_iter().filter_map(|file| extension_key(&file.path)) {
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}

/// `(value, rows)` for each of `values` that `table.column` holds at least once, in the order of `values`.
/// PersistenceKit has no `GROUP BY`, so this is one indexed `COUNT(*)` per value; the enums are closed and small.
pub fn value_counts<E: Copy>(
    rows: &dyn RowStore,
    table: &str,
    column: &str,
    values: &[E],
    text: fn(E) -> &'static str,
) -> Result<Vec<(E, usize)>, StoreError> {
    let mut counts = Vec::new();
    for value in values {
        let predicate = text_eq(table, column, text(*value));
        let count = rows.count(table, Some(&predicate)).map_err(StoreError::Kit)?;
        if count > 0 {
            counts.push((*value, count));
        }
    }
    Ok(counts)
}
