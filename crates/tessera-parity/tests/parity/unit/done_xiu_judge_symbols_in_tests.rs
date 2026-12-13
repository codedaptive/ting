use serde_json::{json, Value};

use super::done_xiu_support::{answers, outcomes};
use crate::done::xiu::judge_symbols_in;
use crate::done::xiu::XiuOutcome::{self, Fail, Pass};

fn listing() -> Value {
    json!({"file": "src/shapes.rs", "hash": "H", "symbols": [
        {"name": "Circle", "start_line": 2, "end_line": 4},
        {"name": "radius", "start_line": 3, "end_line": 3},
        {"name": "area", "start_line": 7, "end_line": 9},
        {"name": "make_circle", "start_line": 12, "end_line": 14},
        {"name": "draw", "start_line": 16, "end_line": 16},
    ]})
}

fn zut_judge_symbols_in() {
    type Edit = fn(&mut Value);
    let rows: [(&str, Edit, [XiuOutcome; 2]); 8] = [
        ("every symbol, disk hash", |_| {}, [Pass, Pass]),
        ("area one line late", |answer| { answer["symbols"][2]["start_line"] = json!(8); }, [Fail, Pass]),
        ("draw ends a line late", |answer| { answer["symbols"][4]["end_line"] = json!(17); }, [Fail, Pass]),
        ("draw missing", |answer| { answer["symbols"].as_array_mut().map(|s| s.pop()); }, [Fail, Pass]),
        ("area without end_line", |answer| { answer["symbols"][2].as_object_mut().map(|s| s.remove("end_line")); }, [Fail, Pass]),
        ("file not repo-relative", |answer| answer["file"] = json!("shapes.rs"), [Fail, Pass]),
        ("old hash", |answer| answer["hash"] = json!("OLD"), [Pass, Fail]),
        ("not JSON", |answer| *answer = json!("index not ready"), [Fail, Fail]),
    ];
    for (case, edit, want) in rows {
        let mut answer = listing();
        edit(&mut answer);
        let text = answer.as_str().map(String::from).unwrap_or_else(|| answer.to_string());
        let set = answers(&[("hash.a2_file.src/shapes.rs", "H")], &[("a2_file", &text)], &[]);
        let ids = ["A2-symbols", "A2-hash"];
        assert_eq!(outcomes(&judge_symbols_in(&set)), ids.into_iter().zip(want).collect::<Vec<_>>(), "{case}");
    }
}

case_table! {
    zut_judge_symbols_in,
}
