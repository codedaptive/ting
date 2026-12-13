use serde_json::{json, Value};

use super::done_xiu_support::{answers, outcomes, SHAPES};
use crate::done::xiu::judge_stale;
use crate::done::xiu::XiuOutcome::{self, Fail, Pass};

const CIRCLE: &str = "pub struct Circle {\n    pub radius: f64,\n}";

/// Circle after `// edited by done-11\n` (21 bytes) was prepended: bytes 111..153, lines 3-5.
fn reread_circle(start_byte: u64, start_line: u64, hash: &str) -> Value {
    json!({"id": "src/shapes.rs::Circle", "file": "src/shapes.rs", "start_byte": start_byte,
        "end_byte": start_byte + 42, "start_line": start_line, "end_line": start_line + 2, "hash": hash, "source": CIRCLE})
}

fn zut_judge_stale() {
    let notes = json!({"id": "notes.txt::Notes", "file": "notes.txt", "hash": "HN", "not_indexed": "Tessera does not index this file."});
    let stale_symbol = json!({"id": "src/shapes.rs::Circle", "stale": true, "hash": "HE"});
    let stale_list = json!({"file": "src/shapes.rs", "stale": true, "hash": "HE", "symbols": []});
    let fresh_list = |line: u64, hash: &str| {
        json!({"file": "src/shapes.rs", "hash": hash, "symbols": [{"name": "Circle", "start_line": line, "end_line": line + 2}]})
    };
    let mut stale_with_source = stale_symbol.clone();
    stale_with_source["source"] = json!(CIRCLE);
    let mut stale_with_symbols = fresh_list(3, "HE");
    stale_with_symbols["stale"] = json!(true);
    let with = |key: &str, value: Value| {
        let mut answer = notes.clone();
        answer[key] = value;
        answer
    };
    let rows: [(&str, Value, Value, Value, [XiuOutcome; 3]); 12] = [
        ("stale branches", notes.clone(), stale_symbol.clone(), stale_list.clone(), [Pass, Pass, Pass]),
        ("re-read branches", notes.clone(), reread_circle(111, 3, "HE"), fresh_list(3, "HE"), [Pass, Pass, Pass]),
        (
            "pre-edit hash",
            notes.clone(),
            json!({"id": "src/shapes.rs::Circle", "stale": true, "hash": "HO"}),
            fresh_list(3, "HO"),
            [Pass, Fail, Fail],
        ),
        (
            "stale under another id",
            notes.clone(),
            json!({"id": "src/shapes.rs::Square", "stale": true, "hash": "HE"}),
            stale_list.clone(),
            [Pass, Fail, Pass],
        ),
        ("stale yet answering", notes.clone(), stale_with_source, stale_with_symbols, [Pass, Fail, Fail]),
        ("fresh at the old lines", notes.clone(), reread_circle(90, 2, "HE"), fresh_list(2, "HE"), [Pass, Fail, Fail]),
        ("unindexed under another path", with("file", json!("src/notes.txt")), stale_symbol.clone(), stale_list.clone(), [Fail, Pass, Pass]),
        ("unindexed with no not_indexed", with("not_indexed", Value::Null), stale_symbol.clone(), stale_list.clone(), [Fail, Pass, Pass]),
        ("unindexed with empty not_indexed", with("not_indexed", json!("")), stale_symbol.clone(), stale_list.clone(), [Fail, Pass, Pass]),
        ("unindexed but stale", with("stale", json!(true)), stale_symbol.clone(), stale_list.clone(), [Fail, Pass, Pass]),
        ("unindexed with source", with("source", json!("Notes")), stale_symbol.clone(), stale_list.clone(), [Fail, Pass, Pass]),
        ("unindexed with symbols", with("symbols", json!([{"name": "Notes"}])), stale_symbol, stale_list, [Fail, Pass, Pass]),
    ];
    let edited = format!("// edited by done-11\n{SHAPES}");
    for (case, unindexed, symbol, list, want) in rows {
        let set = answers(
            &[("hash.a1_unindexed.notes.txt", "HN"), ("hash.a1_stale.src/shapes.rs", "HE"), ("hash.a2_stale.src/shapes.rs", "HE")],
            &[("a1_unindexed", &unindexed.to_string()), ("a1_stale", &symbol.to_string()), ("a2_stale", &list.to_string())],
            &[("a1_stale", "src/shapes.rs", &edited)],
        );
        let ids = ["A1-unindexed", "A1-stale", "A2-stale"];
        assert_eq!(outcomes(&judge_stale(&set)), ids.into_iter().zip(want).collect::<Vec<_>>(), "{case}");
    }
}

case_table! {
    zut_judge_stale,
}
