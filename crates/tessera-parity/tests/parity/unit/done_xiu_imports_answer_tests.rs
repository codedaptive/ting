use serde_json::{json, Value};

use super::done_xiu_support::answers;
use crate::done::xiu::imports_answer;

fn import(line: u64, text: &str, names: &[&str], from: &str) -> Value {
    json!({"line": line, "text": text, "names": names, "from": from})
}

fn zut_imports_answer() {
    let circle = import(1, "use crate::shapes::Circle;", &["Circle"], "crate::shapes");
    for (case, answer, ok) in [
        ("imports key", json!({"file": "src/other.rs", "imports": [circle.clone()]}), true),
        ("another key", json!({"entries": [circle]}), true),
        ("no imports", json!({"imports": []}), false),
        ("wrong line", json!({"imports": [import(2, "use crate::shapes::Circle;", &["Circle"], "crate::shapes")]}), false),
        ("no Circle name", json!({"imports": [import(1, "use crate::shapes::Circle;", &[], "crate::shapes")]}), false),
        ("from elsewhere", json!({"imports": [import(1, "use crate::shapes::Circle;", &["Circle"], "crate::other")]}), false),
        ("other text", json!({"imports": [import(1, "use std::fmt;", &["Circle"], "crate::shapes")]}), false),
    ] {
        let set = answers(&[], &[("c2", &answer.to_string())], &[]);
        assert_eq!(imports_answer(&set).is_ok(), ok, "{case}");
    }
}

case_table! {
    zut_imports_answer,
}
