use persistence_kit::Column;
use persistence_kit::OrderClause;
use persistence_kit::RowStore;
use persistence_kit::StorageError;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared::EdgeKind;
use std::collections::BTreeMap;
use store_kit::StoreError;
use store_row::sql_row;
use store_row::KitRow;
use store_row::RowError;
use store_row::SqlValue;

/// Insert `values` into `table` on `rows` (the caller's transaction); a row whose primary key is already stored is
/// kept and nothing is written. Returns whether a row was inserted. The overlay's `path_tombstones`,
/// `edge_overrides` and `reference_overrides`, and `name_segment_vocab` (`insert_name_segments`), are keyed by their
/// whole row, so writing one twice is a no-op, and the content revision moves only for a real insert
/// (`ChangeCountingRows` notes only a write that succeeded; `name_segment_vocab` is not a content table, so its
/// rows never move it).
pub fn insert_or_ignore(
    rows: &dyn RowStore,
    table: &str,
    values: BTreeMap<String, TypedValue>,
) -> Result<bool, StoreError> {
    match rows.insert(table, values) {
        Ok(_) => Ok(true),
        Err(StorageError::DuplicateKey { .. }) => Ok(false),
        Err(err) => Err(StoreError::Kit(err)),
    }
}

/// `ORDER BY` each of `columns` of `table`, ascending, in that order.
pub fn ascending(table: &str, columns: &[&str]) -> Vec<OrderClause> {
    columns.iter().map(|column| OrderClause::ascending(Column::new(table, *column))).collect()
}

/// `table.kind IN (kinds)`, or `None` for no kinds, which means every kind (the fork's `kinds?: EdgeKind[]`).
pub fn kinds_in(table: &str, kinds: &[EdgeKind]) -> Option<StoragePredicate> {
    if kinds.is_empty() {
        return None;
    }
    let values = kinds.iter().map(|k| TypedValue::Text(k.as_str().to_string())).collect();
    Some(StoragePredicate::In(Column::new(table, "kind"), values))
}

/// The reference kinds resolution settles before the others (the fork's `getUnresolvedReferencesBatchAfter`, #1577).
const PREREQUISITE_KINDS: [&str; 3] = ["imports", "extends", "implements"];

/// `None` for every kind (no term); `Some(true)` for `unresolved_refs.reference_kind IN (imports, extends,
/// implements)`; `Some(false)` for every other kind (`NOT IN` the same list).
pub fn prerequisite_kinds_term(prerequisites: Option<bool>) -> Option<StoragePredicate> {
    let wanted = prerequisites?;
    let kinds = PREREQUISITE_KINDS.iter().map(|k| TypedValue::Text(k.to_string())).collect();
    let kind_in = StoragePredicate::In(Column::new("unresolved_refs", "reference_kind"), kinds);
    Some(if wanted { kind_in } else { StoragePredicate::Not(Box::new(kind_in)) })
}

/// The `columns` of the rows of `table` matching `predicate`, in no particular order, each through `sql_row`. A
/// row that does not convert fails the whole call, as in `query_mapped`.
pub fn projected(
    rows: &dyn RowStore,
    table: &str,
    columns: &[&str],
    predicate: &StoragePredicate,
) -> Result<Vec<BTreeMap<String, SqlValue>>, StoreError> {
    rows.query_projected(table, columns, Some(predicate), &[], None, None)
        .map_err(StoreError::Kit)?
        .into_iter()
        .map(|row| sql_row(row).map_err(StoreError::Row))
        .collect()
}

/// The rows of `table` matching `predicate` (every row for `None`), in `order`, at most `limit`, each read as a
/// `KitRow` and converted by `map` (a `*_from_row` function). A row that does not convert fails the whole call: the
/// store wrote every row, so one that does not read back is corruption, not data to skip.
pub fn query_mapped<T>(
    rows: &dyn RowStore,
    table: &str,
    predicate: Option<&StoragePredicate>,
    order: &[OrderClause],
    limit: Option<usize>,
    map: fn(&KitRow) -> Result<T, RowError>,
) -> Result<Vec<T>, StoreError> {
    let read = rows.query(table, predicate, order, limit, None).map_err(StoreError::Kit)?;
    let mut mapped = Vec::with_capacity(read.len());
    for row in read {
        let row = KitRow::from_kit(row).map_err(StoreError::Row)?;
        mapped.push(map(&row).map_err(StoreError::Row)?);
    }
    Ok(mapped)
}
