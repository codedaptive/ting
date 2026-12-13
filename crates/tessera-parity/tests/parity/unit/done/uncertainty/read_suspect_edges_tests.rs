use std::collections::HashSet;

use crate::done::uncertainty::{read_suspect_edges, SuspectEdges};

fn zut_read_suspect_edges() {
    let answer = r#"{"version": 1, "suspects": [
        {"targetId": "m:save", "targetName": "save", "edges": [
            {"callerId": "m:reenroll", "callerName": "reenroll", "confidence": 0.65},
            {"callerId": "m:seed", "callerName": "seed", "confidence": 0.65}]},
        {"targetId": "m:append", "targetName": "append", "edges": [
            {"callerId": "m:gate", "callerName": "gate", "confidence": 0.7}]}]}
--- exit 0 ---
"#;
    let pairs = |items: &[(&str, &str)]| items.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<HashSet<_>>();
    let want = SuspectEdges {
        ids: pairs(&[("m:reenroll", "m:save"), ("m:seed", "m:save"), ("m:gate", "m:append")]),
        names: pairs(&[("reenroll", "save"), ("seed", "save"), ("gate", "append")]),
    };
    for (case, text, want) in [
        ("two targets", answer, Some(want)),
        ("no suspects", "{\"version\": 1, \"suspects\": []}\n", Some(SuspectEdges::default())),
        ("an error answer", "--- stderr ---\ntessera: no answer\n--- exit 2 ---\n", None),
        ("a target without its id", "{\"suspects\": [{\"targetName\": \"x\", \"edges\": []}]}\n", None),
    ] {
        assert_eq!(read_suspect_edges(text), want, "{case}");
    }
}

case_table! {
    zut_read_suspect_edges,
}
