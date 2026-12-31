use persistence_kit::{RowStore, StoragePredicate};

use crate::database::base::StoreError;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use crate::row::{RowError, SqlValue};

pub(super) fn projected_parked_matches(
    rows: &dyn RowStore,
    predicate: &StoragePredicate,
    columns: &[&str],
    keep: impl Fn(&std::collections::BTreeMap<String, SqlValue>) -> Result<bool, StoreError>,
) -> Result<Vec<(i64, String)>, StoreError> {
    let mut matches = Vec::new();
    for row in projected(rows, "unresolved_refs", columns, predicate)? {
        if !keep(&row)? {
            continue;
        }
        let id = match row.get("id") {
            Some(SqlValue::Integer(id)) => *id,
            found => {
                return Err(StoreError::Row(RowError::WrongType {
                    column: "id",
                    expected: "integer",
                    found: found.cloned().unwrap_or(SqlValue::Null),
                }))
            }
        };
        matches.push((id, text_column(&row, "file_path")?.to_owned()));
    }
    Ok(matches)
}
