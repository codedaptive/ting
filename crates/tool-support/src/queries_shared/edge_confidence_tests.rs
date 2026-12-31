// codechi:test zut
use super::edge_confidence::edge_confidence;
use serde_json::{json, Value};

#[test]
fn confidence_coerces_as_the_fork_reads_it() {
    let cases: Vec<(Option<Value>, f64)> = vec![
        (None, 1.0),
        (Some(Value::Null), 1.0),
        (Some(json!(0.42)), 0.42),
        (Some(json!(true)), 1.0),
        (Some(json!(false)), 0.0),
        (Some(json!(" 0.625 ")), 0.625),
        (Some(json!("  ")), 0.0),
        (Some(json!("oops")), f64::NAN),
        (Some(json!({"a": 1})), f64::NAN),
        (Some(json!([0.5])), f64::NAN),
    ];
    for (value, expected) in cases {
        let got = edge_confidence(value.as_ref());
        assert!(
            got == expected || (got.is_nan() && expected.is_nan()),
            "{value:?}: got {got}, expected {expected}"
        );
    }
}
