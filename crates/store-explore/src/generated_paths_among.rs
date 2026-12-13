//! `Store::generated_paths_among`: bounded probes of the indexed generated-content signal.

use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use std::collections::BTreeSet;
use store_connection::Database;
use store_kit::StoreError;
use store_query::projected;
use store_query::text_column;
use store_query::text_eq;

/// `generated_paths_among`: bounded probes of the indexed generated-content signal.
pub fn generated_paths_among(db: &Database, paths: &[&str]) -> Result<BTreeSet<String>, StoreError> {
    let unique: BTreeSet<_> = paths.iter().copied().collect();
    let mut found = BTreeSet::new();
    if unique.is_empty() {
        return Ok(found);
    }
    let rows = db.rows();
    // pragma_table_info is a table-valued PRAGMA with a hidden `arg` column, queried through the Kit's
    // normal table/column API. No raw SQL or scalar-expression identifier is passed to the Kit.
    let schema = StoragePredicate::And(vec![
        text_eq("pragma_table_info", "arg", "files"),
        text_eq("pragma_table_info", "name", "generated"),
    ]);
    if rows
        .query_projected("pragma_table_info", &["name"], Some(&schema), &[], Some(1), None)
        .map_err(StoreError::Kit)?
        .is_empty()
    {
        return Ok(found);
    }
    let unique: Vec<_> = unique.into_iter().collect();
    for chunk in unique.chunks(500) {
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(Column::new("files", "generated"), TypedValue::Int(1)),
            StoragePredicate::In(
                Column::new("files", "path"),
                chunk.iter().map(|path| TypedValue::Text((*path).into())).collect(),
            ),
        ]);
        for row in projected(rows.as_ref(), "files", &["path"], &predicate)? {
            found.insert(text_column(&row, "path")?.into());
        }
    }
    Ok(found)
}
