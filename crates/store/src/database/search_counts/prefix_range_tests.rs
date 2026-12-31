// codechi:test zut
use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::prefix_range::prefix_range;

fn bounds(predicate: &StoragePredicate) -> Vec<(&'static str, Column, TypedValue)> {
    match predicate {
        StoragePredicate::And(parts) => parts.iter().flat_map(bounds).collect(),
        StoragePredicate::Gte(column, value) => vec![("gte", column.clone(), value.clone())],
        StoragePredicate::Lt(column, value) => vec![("lt", column.clone(), value.clone())],
        other => panic!("unexpected predicate {other:?}"),
    }
}

#[test]
fn prefix_range_spans_exactly_the_prefixed_strings() {
    let column = Column::new("nodes", "qualified_name");
    let text = |value: &str| TypedValue::Text(value.to_string());
    let cases: &[(&str, &[(&str, &str)])] = &[
        ("ab", &[("gte", "ab"), ("lt", "ac")]),
        ("", &[("gte", "")]),
        ("a\u{10FFFF}", &[("gte", "a\u{10FFFF}"), ("lt", "b")]),
    ];
    for &(prefix, expected) in cases {
        let expected: Vec<_> = expected.iter().map(|&(op, value)| (op, column.clone(), text(value))).collect();
        assert_eq!(bounds(&prefix_range("nodes", "qualified_name", prefix)), expected, "prefix {prefix:?}");
    }
}
