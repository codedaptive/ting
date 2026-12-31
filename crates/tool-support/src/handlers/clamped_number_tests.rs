// codechi:test zut
use serde_json::{json, Map, Value};

use super::clamped_number::clamped_number;

fn args(value: Value) -> Map<String, Value> {
    let mut map = Map::new();
    map.insert("limit".into(), value);
    map
}

#[test]
fn absent_zero_and_not_a_number_take_the_fallback() {
    assert_eq!(clamped_number(&Map::new(), "limit", 20.0, 1.0, 100.0), 20.0);
    for value in [json!(null), json!(0), json!("x"), json!(""), json!([1])] {
        assert_eq!(
            clamped_number(&args(value.clone()), "limit", 20.0, 1.0, 100.0),
            20.0,
            "{value}"
        );
    }
}

#[test]
fn a_number_or_numeric_string_is_held_to_the_range() {
    assert_eq!(
        clamped_number(&args(json!(5)), "limit", 20.0, 1.0, 100.0),
        5.0
    );
    assert_eq!(
        clamped_number(&args(json!(" 7 ")), "limit", 20.0, 1.0, 100.0),
        7.0
    );
    assert_eq!(
        clamped_number(&args(json!(500)), "limit", 20.0, 1.0, 100.0),
        100.0
    );
    assert_eq!(
        clamped_number(&args(json!(-3)), "limit", 20.0, 1.0, 100.0),
        1.0
    );
    assert_eq!(
        clamped_number(&args(json!(2.5)), "limit", 20.0, 1.0, 100.0),
        2.5
    );
}
