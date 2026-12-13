use super::*;

pub(super) fn zit_incomplete_index_json_answers() {
    let repo = IndexedRepo::new("incomplete-json", &[("src/lib.rs", SOURCE)]);
    let rows = [
        ("symbol", "symbol", json!({"symbol":"target"}), false),
        ("symbols-in", "symbols_in", json!({"file":"src/lib.rs"}), false),
        ("suspects", "suspects", json!({"format":"json"}), false),
        ("grep", "grep", json!({"pattern":"marker", "json":true}), false),
        ("references-miss", "references", json!({"symbol":"zzzqqq"}), true),
        ("reachable-miss", "reachable", json!({"symbol":"zzzqqq"}), true),
        ("orphaned-by-miss", "orphaned_by", json!({"symbols":["zzzqqq"]}), true),
        ("inline-check-miss", "inline_check", json!({"symbol":"zzzqqq"}), true),
    ];
    let mut failures = Vec::new();
    for (incomplete, state) in [(false, "complete"), (true, "incomplete")] {
        if incomplete {
            Store::open_writer(&database_path(repo.root())).unwrap().begin_index_job(1000).unwrap();
        }
        for (name, tool, args, miss) in &rows {
            let result = repo.call(tool, args.clone());
            let text = &result.content[0].text;
            let parsed = serde_json::from_str::<Value>(text);
            let ok = parsed.as_ref().is_ok_and(|value| {
                let completeness = value.get("completeness");
                let index = value.get("indexState").is_some();
                let marked = if incomplete {
                    completeness == Some(&json!({"complete":false,"reasons":[{"kind":"incomplete-index","detail":"the index's last build or sync did not finish"}]}))
                        && text.find("\"completeness\"").zip(text.find("\"indexState\"")).is_some_and(|(a, b)| a < b) && index
                } else {
                    completeness.is_none() && index
                };
                let missed = !miss
                    || value.get("candidates") == Some(&json!([]))
                        && value.get("not_found").and_then(Value::as_str).is_some_and(|message| !message.is_empty())
                        && value.as_object().is_some_and(|object| object.len() == if incomplete { 4 } else { 3 });
                marked && missed
            });
            if result.is_error || !ok {
                failures.push(format!("{name}/{state}: {text:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
