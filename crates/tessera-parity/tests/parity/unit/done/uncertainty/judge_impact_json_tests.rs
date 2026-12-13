use serde_json::{json, Value};

use crate::done::RuleOutcome;
use crate::done::uncertainty::judge_impact_json;

/// An impact JSON answer: root r, caller a unmarked, caller b name-only (rule 49's `"confidence": <n>,
/// "nameOnly": <bool>`), with `edge_b` in place of b's edge and b's entry marked `b_marked`.
fn answer(edge_b: Value, b_marked: Value) -> String {
    let entry = |id: &str, marked: Value| json!({"id": id, "name": id, "startLine": 1, "uncertainPath": marked});
    let body = json!({
        "symbol": "r",
        "definitions": [{
            "roots": ["r"],
            "affected": [entry("r", json!(false)), entry("a", json!(false)), entry("b", b_marked.clone())],
            "edges": [{"source": "a", "target": "r", "kind": "calls"}, edge_b],
        }],
        "affected": [{"name": "b", "startLine": 1, "uncertainPath": b_marked}],
    });
    format!("{body:#}\n--- exit 0 ---\n")
}

fn zut_judge_impact_json() {
    let marked = json!({"source": "b", "target": "r", "kind": "calls", "confidence": 0.7, "nameOnly": true});
    let half = json!({"source": "b", "target": "r", "kind": "calls", "confidence": 0.7});
    let plain = json!({"source": "b", "target": "r", "kind": "calls"});
    for (case, text, want) in [
        ("well formed", answer(marked.clone(), json!(true)), (None, None)),
        ("confidence without nameOnly", answer(half, json!(false)), (Some("b → r"), None)),
        ("b reached only through a marked edge but not marked", answer(marked, json!(false)), (None, Some("b:1 is reached only"))),
        ("b marked though its edge is not", answer(plain, json!(true)), (None, Some("b:1 is marked"))),
        ("an entry without uncertainPath", answer(json!({}), json!(null)), (None, Some("b:1 carries no boolean"))),
        ("not JSON", "No impact\n--- exit 0 ---\n".to_string(), (Some("not an impact JSON"), Some("not an impact JSON"))),
    ] {
        let verdicts = judge_impact_json("impact/q-json", &text);
        assert_eq!(verdicts.len(), 2, "{case}");
        assert!(verdicts.iter().all(|v| v.rule == 49 && v.answer == "impact/q-json"), "{case}");
        assert_eq!(verdicts[0].owner, "tools crates/tool-nav/src/handlers/impact/impact_json.rs:112");
        assert_eq!(verdicts[1].owner, "tools crates/tool-nav/src/handlers/impact/uncertain_entries.rs:14");
        for (verdict, expected) in verdicts.iter().zip([want.0, want.1]) {
            match expected {
                None => assert_eq!(verdict.outcome, RuleOutcome::Pass, "{case}"),
                Some(part) => assert!(matches!(&verdict.outcome, RuleOutcome::Fail(f) if f.contains(part)), "{case}: {verdict:?}"),
            }
        }
    }
}

case_table! {
    zut_judge_impact_json,
}
