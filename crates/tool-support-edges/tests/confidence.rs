use serde_json::{json, Value};
use tool_support_edges::{confidence_json, edge_confidence};

#[test]
fn confidence_inputs() {
    assert_eq!(edge_confidence(None), 1.0);
    for (value, expected) in [
        (Value::Null, 1.0), (json!(true), 1.0), (json!(false), 0.0),
        (json!(" "), 0.0), (json!(" 0.6 "), 0.6), (json!(0.5), 0.5),
    ] {
        assert_eq!(edge_confidence(Some(&value)), expected);
    }
    for value in [json!("invalid"), json!([]), json!({})] {
        assert!(edge_confidence(Some(&value)).is_nan());
    }
}

#[test]
fn confidence_output() {
    let bound = 1_i64 << 53;
    for n in [-bound, 0, bound] {
        assert_eq!(confidence_json(n as f64), json!(n));
    }
    assert_eq!(confidence_json(-0.0).to_string(), "0");
    for n in [0.6, (bound + 2) as f64] {
        assert!(confidence_json(n).is_f64());
        assert_eq!(confidence_json(n).as_f64(), Some(n));
    }
    for n in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        assert_eq!(confidence_json(n), Value::Null);
    }
}
