use serde_json::{json, Value};

use crate::done::xiu::answer_values;

fn zut_answer_values() {
    for (case, answer, want) in [
        ("object", json!({"a": "x", "b": [1]}), vec![json!("x"), json!([1])]),
        ("empty object", json!({}), vec![]),
        ("array is not an object", json!(["x"]), vec![]),
        ("string", json!("x"), vec![]),
    ] {
        assert_eq!(answer_values(&answer).cloned().collect::<Vec<Value>>(), want, "{case}");
    }
}

case_table! {
    zut_answer_values,
}
