use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::text_eq::text_eq;
use crate::database::keys::EdgeKey;
use crate::row::ABSENT_COORDINATE;

pub(in crate::database) fn edge_key_matches(key: &EdgeKey) -> StoragePredicate {
    StoragePredicate::And(vec![
        text_eq("edges", "source", &key.source),
        text_eq("edges", "target", &key.target),
        text_eq("edges", "kind", key.kind.as_str()),
        coordinate_eq("line", key.line),
        coordinate_eq("col", key.col),
    ])
}

fn coordinate_eq(column: &str, value: Option<u32>) -> StoragePredicate {
    StoragePredicate::Eq(
        Column::new("edges", column),
        TypedValue::Int(value.map_or(ABSENT_COORDINATE, i64::from)),
    )
}
