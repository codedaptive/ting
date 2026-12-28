// codechi:test rit
//! Answers without their own completeness report an interrupted index job; empty and not-found answers are rows too,
//! and an empty blast answer has its own test. Module-path and imports rows live in
//! `tool-parse-check`'s `xiu_incomplete_index_answers.rs`; changed rows live in `tool-changed`'s `xiu_changed.rs`.

use std::sync::Arc;

use serde_json::{json, Value};
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::{OpenProjects, ProjectOpener};
use ::server_core::protocol::{ToolCall, ToolResult};
use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};
use ::store::{location::database_path, Store, StoreBatch};
use ::tool_explore::handlers::explore::handle_explore::handle_explore;
use ::tool_grep::handlers::grep::handle_grep::handle_grep;
use ::tool_nav::handlers::callees::handle_callees::handle_callees;
use ::tool_nav::handlers::files::handle_files::handle_files;
use ::tool_nav::handlers::search::handle_search::handle_search;
use ::tool_node::handlers::node::handle_node::handle_node;
use ::tool_status::handlers::status::handle_status::handle_status;
use ::tool_support::project::{open_indexed_project, IndexedProject};

use crate::blast_repo::BlastRepo;
use crate::indexed_repo::IndexedRepo;

fn detail(folder: &std::path::Path) -> String {
    format!("the index's last build or sync did not finish in {}, and a sync is finishing it", folder.display())
}

const SOURCE: &str = "pub fn target() { let marker = 7; }\npub fn caller() { target(); }\n";

fn text_answer(project: &IndexedProject, name: &str, args: &Value) -> ToolResult {
    let args = args.as_object().unwrap();
    match name {
        "status" => handle_status(project, args, None, None),
        "files" => handle_files(project, args, None),
        "search" => handle_search(project, args, None),
        "grep" => handle_grep(project, args, None),
        "explore" => handle_explore(project, args, None),
        "node-symbol" | "node-file" => handle_node(project, args, None),
        "callees" => handle_callees(project, args, None),
        _ => unreachable!(),
    }
}

#[test]
fn zit_incomplete_index_text_answers() {
    let repo = IndexedRepo::new("incomplete-text", &[("src/lib.rs", SOURCE)]);
    let project = repo.project();
    // An empty prefix puts no check on how the answer starts. A miss row goes through the registry, named before its "-miss".
    let rows = [
        ("status", json!({}), ""),
        ("files", json!({"format":"flat"}), ""),
        ("search", json!({"query":"target"}), ""),
        ("grep", json!({"pattern":"marker"}), ""),
        ("explore", json!({"query":"target"}), ""),
        ("node-symbol", json!({"symbol":"target"}), ""),
        ("node-file", json!({"file":"src/lib.rs"}), ""),
        ("callees", json!({"symbol":"caller"}), ""),
        ("suspects", json!({}), ""),
        ("explore-miss", json!({"query":"ghostWidgetFactory outbox"}), "No relevant code found for \"ghostWidgetFactory outbox\""),
        ("search-miss", json!({"query":"zzzqqq"}), "No results found for \"zzzqqq\""),
        ("node-miss", json!({"symbol":"zzzqqq"}), "No symbol \"zzzqqq\" found in the index"),
    ];
    let mut failures = Vec::new();
    for (incomplete, state) in [(false, "complete"), (true, "incomplete")] {
        if incomplete {
            Store::open_writer(&database_path(repo.root())).unwrap().begin_index_job(1000).unwrap();
        }
        for (name, args, prefix) in &rows {
            let result = match name.strip_suffix("-miss") {
                Some(tool) => repo.call(tool, args.clone()),
                None if *name == "suspects" => repo.call("suspects", args.clone()),
                None => text_answer(&project, name, args),
            };
            let text = &result.content[0].text;
            let expected = format!("\n\nMay be missing edges: {}\nIndex: no revision write 1", detail(repo.root()));
            let ok = if incomplete { text.ends_with(&expected) } else {
                !text.contains("May be missing edges:") && !text.lines().any(|line| line == "Complete.")
                    && text.ends_with("\n\nIndex: no revision write 1")
            };
            if result.is_error || !ok || !text.starts_with(prefix) {
                failures.push(format!("{name}/{state}: {text:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn zit_incomplete_index_text_answer_with_pending_references() {
    let rows = [
        (1, "1 reference waits for resolution"),
        (2, "2 references wait for resolution"),
        (1000, "1,000 references wait for resolution"),
    ];
    let mut failures = Vec::new();
    for (count, clause) in rows {
        let repo = IndexedRepo::new("incomplete-pending", &[("src/lib.rs", SOURCE)]);
        let store = Store::open_writer(&database_path(repo.root())).unwrap();
        let reference = UnresolvedReference {
            from_node_id: "pending-source".into(),
            reference_name: "missing".into(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line: 1,
            column: 1,
            file_path: Some("src/lib.rs".into()),
            language: None,
            candidates: None,
            row_id: None,
        };
        let references = vec![reference; count];
        store.write_batch(&StoreBatch { references: &references, ..StoreBatch::default() }).unwrap();
        store.begin_index_job(1000).unwrap();
        store.close().unwrap();
        let result = text_answer(&repo.project(), "search", &json!({"query":"target"}));
        let text = &result.content[0].text;
        let expected = format!("\n\nMay be missing edges: {}: {clause}\nIndex: no revision write 1", detail(repo.root()));
        if result.is_error || !text.ends_with(&expected) {
            failures.push(format!("{count}: {text:?}; expected ending {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn zit_incomplete_index_json_answers() {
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
                    completeness == Some(&json!({"complete":false,"reasons":[{"kind":"incomplete-index","detail":detail(repo.root())}]}))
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

#[test]
fn zit_held_job_empty_blast_carries_incomplete_index() {
    let repo = BlastRepo::new("held-empty");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.commit("initial");
    repo.index();
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: repo.root.clone(),
        focus: Vec::new(),
        args: serde_json::Map::new(),
        anchor: RepoAnchor { launch_dir: repo.root.clone(), root: repo.root.clone(), common_dir: None },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let prefix = "blast radius — working tree vs HEAD (depth 2)\n  changed: 0 files in 0 areas, 0 seed symbols\n  impacted: 0 symbols in 0 areas\n\nno indexed dependents outside the changed files themselves";
    for held in [false, true] {
        let ending = if held {
            format!("\n\nMay be missing edges: {}\nIndex: no revision write 1", detail(&repo.root))
        } else {
            "\n\nIndex: no revision write 1".to_string()
        };
        if held {
            Store::open_writer(&database_path(&repo.root)).unwrap().begin_index_job(1000).unwrap();
        }
        let result = ::cli::registry::tool_registry().get("blast").unwrap().call(&call).unwrap();
        assert!(!result.is_error, "held={held}: {:?}", result.content);
        assert_eq!(result.content.len(), 1, "held={held}");
        assert_eq!(result.content[0].text, format!("{prefix}{ending}"), "held={held}");
    }
}
