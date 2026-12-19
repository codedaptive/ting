use persistence_kit::{RowStore, StoragePredicate};

use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::query::ascending::ascending;
use crate::row::{unresolved_reference_from_row, ColumnSource, KitRow, SqlValue};

pub(super) fn projected_copy_rows(
    rows: &dyn RowStore,
    predicate: &StoragePredicate,
) -> Result<Vec<(i64, ReferenceKey, usize)>, StoreError> {
    let columns = ["id", "from_node_id", "reference_name", "reference_kind", "line", "col", "copy_ordinal"];
    let order = ascending("unresolved_refs", &["id"]);
    let read = rows
        .query_projected("unresolved_refs", &columns, Some(predicate), &order, None, None)
        .map_err(StoreError::Kit)?;
    let mut copies = Vec::with_capacity(read.len());
    for row in read {
        let row = KitRow::from_kit(row).map_err(StoreError::Row)?;
        let Some(SqlValue::Integer(value)) = row.column("copy_ordinal") else { continue };
        let Ok(ordinal) = usize::try_from(*value) else { continue };
        let reference = unresolved_reference_from_row(&row).map_err(StoreError::Row)?;
        if let Some(id) = reference.row_id {
            copies.push((id, ReferenceKey::from(&reference), ordinal));
        }
    }
    Ok(copies)
}
