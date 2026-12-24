use persistence_kit::RowStore;

use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::read::integer;
use crate::StoreError;

pub(super) fn counter_value(rows: &dyn RowStore, counter: &str) -> Result<i64, StoreError> {
    let table = "registry_counters";
    let predicate = text_eq(table, "counter", counter);
    Ok(query_mapped(rows, table, Some(&predicate), &[], None, |row| integer(row, "next_id"))?
        .pop().unwrap_or(1))
}
