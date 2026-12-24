use persistence_kit::{Column, StoragePredicate, TypedValue};

pub(super) fn id_eq(table: &str, column: &str, id: i64) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, column), TypedValue::Int(id))
}
