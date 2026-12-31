use persistence_kit::{Column, StoragePredicate, TypedValue};

pub(in crate::database) fn missing_symbols_candidates() -> StoragePredicate {
    StoragePredicate::Or(vec![
        StoragePredicate::Eq(Column::new("files", "node_count"), TypedValue::Int(0)),
        StoragePredicate::IsNotNull(Column::new("files", "errors")),
    ])
}
