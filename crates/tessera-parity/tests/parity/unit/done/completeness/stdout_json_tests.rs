use serde_json::json;

use crate::done::completeness::{read_done_answer, stdout_json};

fn zut_stdout_json() {
    for (case, text, expected) in [
        ("an object", "{\n  \"basis\": \"graph-reachability\"\n}\n--- exit 0 ---\n", Some(json!({"basis": "graph-reachability"}))),
        ("stderr is not read", "{}\n--- stderr ---\nwarning\n--- exit 0 ---\n", Some(json!({}))),
        ("text", "Complete.\nIndex: abc write 1\n--- exit 0 ---\n", None),
        ("an array is no answer object", "[1, 2]\n--- exit 0 ---\n", None),
    ] {
        let answer = read_done_answer("cli\tcallers/q.cli-json\tcallers\tq\t-j", text).unwrap();
        assert_eq!(stdout_json(&answer), expected, "{case}");
    }
}

case_table! {
    zut_stdout_json,
}
