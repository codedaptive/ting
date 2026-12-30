use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::prefix_upper_bound::prefix_upper_bound;

pub(in crate::database) fn prefix_range(table: &str, column: &str, prefix: &str) -> StoragePredicate {
    let lower = StoragePredicate::Gte(Column::new(table, column), TypedValue::Text(prefix.to_string()));
    match prefix_upper_bound(prefix) {
        Some(upper) => StoragePredicate::And(vec![
            lower,
            StoragePredicate::Lt(Column::new(table, column), TypedValue::Text(upper)),
        ]),
        None => lower,
    }
}
