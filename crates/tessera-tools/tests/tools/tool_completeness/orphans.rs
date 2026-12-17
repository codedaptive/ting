use super::*;

pub(super) fn orphans_completeness() {
    let mut failures = Vec::new();
    for (label, added, count, guessed, line, completeness) in [
        ("empty", "", 0, 0, "Complete.", json!({"complete":true,"reasons":[]})),
        ("complete", "pub fn orphaned_function() {}\n", 1, 0, "Complete.", json!({"complete":true,"reasons":[]})),
        ("inherent", "impl Widget { pub fn action(&self) {} }\n", 1, 0, "Complete.",
            json!({"complete":true,"reasons":[]})),
        ("dynamic", "impl Widget { fn speak(&self) {} }\n", 1, 0, "May be missing edges: dynamic dispatch can reach speak", json!({"complete":false,"reasons":[{"kind":"dynamic","detail":"dynamic dispatch can reach speak"}]})),
        ("name-only", "", 0, 1, "May be missing edges: 1 edge bound by name only", json!({"complete":false,"reasons":[{"kind":"name-only","detail":"1 edge bound by name only"}]})),
        ("unresolved", "", 0, 1, "May be missing edges: 3 unresolved references named is_match", json!({"complete":false,"reasons":[{"kind":"unresolved","detail":"3 unresolved references named is_match"}]})),
    ] {
        let repo = BlastRepo::new(&format!("completeness-orphans-{label}"));
        repo.write("src/lib.rs", "pub struct Widget;\n");
        let method = "impl LiteralStrategy { pub fn is_match(&self, x: &str) -> bool { x.is_empty() } }\n";
        if label == "name-only" { repo.write("z.ts", NAME_CALLER); }
        if label == "unresolved" { repo.write("src/unresolved.rs", &UNRESOLVED.replace(method, "")); }
        repo.commit("base");
        repo.git(&["tag", "base"]);
        repo.write("src/lib.rs", &format!("pub struct Widget;\n{added}"));
        if label == "name-only" { repo.write("a.ts", "export function crossTarget() { return 1; }\n"); }
        if label == "unresolved" { repo.write("src/extra.rs", method); }
        if !added.is_empty() || label == "name-only" || label == "unresolved" {
            repo.commit("add symbol");
        }
        repo.index();
        let project = repo.project();
        for format in ["text", "json"] {
            let args = json!({"base":"base", "format":format});
            let result = handle_orphans(&project, args.as_object().unwrap(), None);
            let text = &result.content[0].text;
            if result.is_error {
                failures.push(format!("{label}/{format}: tool error {text:?}"));
                continue;
            }
            if format == "text" {
                for expected in [format!("symbols with no callers found ({count})"), format!("symbols with no callers found unless the guess is right ({guessed})")] {
                    if !text.lines().any(|actual| actual == expected) {
                        failures.push(format!("{label}/text: missing {expected:?}; got {text:?}"));
                    }
                }
                if !text.ends_with(&format!("{line}\nIndex: no revision write 1\n")) {
                    failures.push(format!("{label}/text: expected completeness {line:?} and index state; got {text:?}"));
                }
            } else {
                match serde_json::from_str::<Value>(text) {
                    Ok(value) if value.get("completeness") == Some(&completeness) => {}
                    _ => failures.push(format!("{label}/json: expected {completeness}; got {text:?}")),
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

pub(super) fn tool_completeness_parse_failure() {
    let repo = BlastRepo::new("completeness-parse-failure");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.write("src/broken.rs", "}\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned_function() {}\n");
    repo.commit("add symbol");
    repo.index();
    let store = ::store_handle::Store::open_writer(&::store_location::database_path(&repo.root)).unwrap();
    let mut file = store.file_by_path("src/broken.rs").unwrap().unwrap();
    file.errors = Some(vec![::shared_model::ExtractionError {
        message: "extraction failed".into(), file_path: Some("src/broken.rs".into()),
        line: None, column: None, severity: ::shared_model::Severity::Error, code: Some("parse_error".into()),
    }]);
    store.write_batch(&::graph_data::StoreBatch { files: &[file], ..Default::default() }).unwrap();
    // The fixture starts a job it never finishes, so the answer also reads incomplete-index.
    store.begin_index_job(1_700_000_000_000).unwrap();
    let project = repo.project();
    let mut failures = Vec::new();
    for (label, result) in [
        ("callers", handle_callers(&project, json!({"symbol":"target"}).as_object().unwrap(), None)),
        ("impact", handle_impact(&project, json!({"symbol":"target"}).as_object().unwrap(), None)),
        ("orphans", handle_orphans(&project, json!({"base":"base"}).as_object().unwrap(), None)),
    ] {
        let text = &result.content[0].text;
        let line = "May be missing edges: 1 file not in the index; the index's last build or sync did not finish";
        if result.is_error || !text.trim_end().ends_with(&format!("{line}\nIndex: no revision write 1")) {
            failures.push(format!("{label}: expected {line:?} and index state; got {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
