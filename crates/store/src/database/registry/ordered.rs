use persistence_kit::RowStore;

use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::row::{KitRow, RowError};
use crate::StoreError;

pub(super) fn ordered<T>(
    rows: &dyn RowStore,
    table: &str,
    columns: &[&str],
    decode: fn(&KitRow) -> Result<T, RowError>,
) -> Result<Vec<T>, StoreError> {
    let order = ascending(table, columns);
    query_mapped(rows, table, None, &order, None, decode)
}
