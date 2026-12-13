use serde_json::{json, Value};

use super::done_xiu_support::{answers, outcomes};
use crate::done::xiu::judge_candidates;
use crate::done::xiu::XiuOutcome::{self, Fail, Pass};

fn draw(file: &str, hash: &str) -> Value {
    json!({"id": format!("{file}::draw"), "name": "draw", "kind": "function", "file": file,
        "start_line": 1, "end_line": 1, "start_byte": 0, "end_byte": 16, "hash": hash})
}

fn zut_judge_candidates() {
    let shapes = draw("src/shapes.rs", "HS");
    let other = draw("src/other.rs", "HO");
    let mut with_source = other.clone();
    with_source["source"] = json!("pub fn draw() {}");
    let mut no_end = other.clone();
    no_end.as_object_mut().map(|o| o.remove("end_byte"));
    let rows: [(&str, Value, XiuOutcome); 6] = [
        ("both files", json!({"candidates": [shapes.clone(), other]}), Pass),
        ("one candidate", json!({"candidates": [shapes.clone()]}), Fail),
        ("same file twice", json!({"candidates": [shapes.clone(), shapes.clone()]}), Fail),
        ("other file's hash on the wrong file", json!({"candidates": [shapes.clone(), draw("src/other.rs", "HS")]}), Fail),
        ("a candidate with source", json!({"candidates": [shapes.clone(), with_source]}), Fail),
        ("a candidate without end_byte", json!({"candidates": [shapes, no_end]}), Fail),
    ];
    for (case, answer, want) in rows {
        let set = answers(
            &[("hash.a1_candidates.src/shapes.rs", "HS"), ("hash.a1_candidates.src/other.rs", "HO")],
            &[("a1_candidates", &answer.to_string())],
            &[],
        );
        assert_eq!(outcomes(&judge_candidates(&set)), [("A1-candidates", want)], "{case}");
    }
}

case_table! {
    zut_judge_candidates,
}
