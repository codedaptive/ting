use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::error_code_present::error_code_present;
use super::missing_symbols_predicate::missing_symbols_predicate;

pub(in crate::database) fn no_extractor_predicate() -> StoragePredicate {
    StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("files", "node_count"), TypedValue::Int(0)),
        error_code_present("no_extractor"),
        StoragePredicate::Not(Box::new(missing_symbols_predicate())),
    ])
}
