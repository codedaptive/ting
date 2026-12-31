use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use crate::database::base::store_error::StoreError;
use crate::database::query::text_eq::text_eq;
use crate::row::RowError;

pub(in crate::database) fn value_counts<E: Copy>(
    rows: &dyn RowStore,
    table: &str,
    column: &'static str,
    values: &[E],
    text: fn(E) -> &'static str,
) -> Result<Vec<(E, usize)>, StoreError> {
    let mut counts = Vec::new();
    for value in values {
        let predicate = text_eq(table, column, text(*value));
        let count = rows
            .count(table, Some(&predicate))
            .map_err(StoreError::Kit)?;
        if count > 0 {
            counts.push((*value, count));
        }
    }
    if rows.count(table, None).map_err(StoreError::Kit)? <= counts.iter().map(|(_, count)| count).sum::<usize>() {
        return Ok(counts);
    }
    match unknown_value(rows, table, column, values, text)? {
        Some(value) => Err(StoreError::Row(RowError::UnknownValue { column, value })),
        None => Ok(counts),
    }
}

fn unknown_value<E: Copy>(
    rows: &dyn RowStore,
    table: &str,
    column: &str,
    values: &[E],
    text: fn(E) -> &'static str,
) -> Result<Option<String>, StoreError> {
    let known = values.iter().map(|value| TypedValue::Text(text(*value).to_string())).collect();
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::IsNotNull(Column::new(table, column)),
        StoragePredicate::Not(Box::new(StoragePredicate::In(Column::new(table, column), known))),
    ]);
    let found = rows
        .query_projected(table, &[column], Some(&predicate), &[], Some(1), None)
        .map_err(StoreError::Kit)?;
    Ok(found.first().map(|row| match row.get(column) {
        Some(TypedValue::Text(value)) => value.clone(),
        other => format!("{other:?}"),
    }))
}
