//! Answers without their own completeness report an interrupted index job; empty and not-found answers are rows too,
//! and an empty blast answer has its own test. Module-path and imports rows live in
//! `tool-parse-check`'s `xiu_incomplete_index_answers.rs`; changed rows live in `tool-changed`'s `xiu_changed.rs`.

use std::sync::Arc;

use serde_json::{json, Value};
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::{OpenProjects, ProjectOpener};
use ::server_core::protocol::{ToolCall, ToolResult};
use ::shared::{EdgeKind, Language, ReferenceKind, UnresolvedReference};
use ::shared::test_support::TempDir;
use ::store::{location::database_path, LayeredStore, Store, StoreBatch};
use ::tool_support::project::open_indexed_project_over::open_indexed_project_over;
use ::tool_support::project::with_indexed_project::with_indexed_project;
use ::tool_explore::handlers::explore::handle_explore::handle_explore;
use ::tool_grep::handlers::grep::handle_grep::handle_grep;
use ::tool_nav::handlers::callees::handle_callees::handle_callees;
use ::tool_nav::handlers::callers::handle_callers::handle_callers;
use ::tool_support::handlers::one_state_answer::OneStateAnswer;
use ::tool_support::handlers::one_state_json_with_folder::one_state_json_with_folder;
use ::tool_support::handlers::one_state_text_with_folder::one_state_text_with_folder;
use ::tool_support::handlers::read_moved_caught_up::read_moved_caught_up;
use ::tool_nav::handlers::files::handle_files::handle_files;
use ::tool_nav::handlers::search::handle_search::handle_search;
use ::tool_node::handlers::node::handle_node::handle_node;
use ::tool_orphans::handlers::orphans::handle_orphans;
use ::tool_status::handlers::status::handle_status::handle_status;
use ::tool_support::project::{open_indexed_project, IndexedProject};

use crate::blast_repo::BlastRepo;
use crate::indexed_repo::IndexedRepo;

const DETAIL: &str = "the index's last build or sync did not finish, and a sync is finishing it";
const SOURCE: &str = "pub fn target() { let marker = 7; }\npub fn caller() { target(); }\n";

fn text_answer(project: &IndexedProject, name: &str, args: &Value) -> ToolResult {
    let args = args.as_object().unwrap();
    match name {
        "status" => handle_status(project, args, None),
        "files" => handle_files(project, args, None),
        "search" => handle_search(project, args, None),
        "grep" => handle_grep(project, args, None),
        "explore" => handle_explore(project, args, None),
        "node-symbol" | "node-file" | "node-code" => handle_node(project, args, None),
        "callees" => handle_callees(project, args, None),
        _ => unreachable!(),
    }
}

#[test]
fn zit_incomplete_index_text_answers() {
    let repo = IndexedRepo::new("incomplete-text", &[("src/lib.rs", SOURCE)]);
    let project = repo.project();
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
            let expected = format!("\n\nMay be missing edges: {DETAIL}\nIndex: no revision write 1");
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

fn insert_pending(writer: &Store, count: u32) {
    let caller = writer.nodes_by_name("caller").unwrap().remove(0).id;
    let references = pending_references(caller, count);
    writer.write_batch(&StoreBatch { references: &references, ..StoreBatch::default() }).unwrap();
}

fn pending_references(caller: String, count: u32) -> Vec<UnresolvedReference> {
    (0..count).map(|line| UnresolvedReference {
        from_node_id: caller.clone(),
        reference_name: format!("waiting_{line}"),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: line + 1,
        column: 0,
        file_path: Some("src/lib.rs".into()),
        language: Some(Language::Rust),
        candidates: None,
        row_id: None,
    }).collect()
}

fn check_pending_text_answers(count: u32, marked: bool, resolved: bool, overlay: bool, detail: Option<&str>) {
    let repo = IndexedRepo::new("pending-text", &[("src/lib.rs", SOURCE)]);
    let writer = Store::open_writer(&database_path(repo.root())).unwrap();
    insert_pending(&writer, count);
    if resolved {
        let ids: Vec<_> = writer.pending_references_after(0, usize::try_from(count).unwrap(), None).unwrap()
            .iter().map(|reference| reference.row_id.unwrap()).collect();
        writer.delete_references_by_row_id(&ids).unwrap();
    }
    if marked {
        writer.begin_index_job(1000).unwrap();
    }
    writer.close().unwrap();

    let layer_dir = TempDir::new("pending-overlay");
    if overlay {
        std::fs::create_dir_all(layer_dir.path.join("src")).unwrap();
        std::fs::write(layer_dir.path.join("src/lib.rs"), SOURCE).unwrap();
        let layer = LayeredStore::create(
            &database_path(&layer_dir.path),
            Box::new(Store::open_reader(&database_path(repo.root())).unwrap()),
        ).unwrap();
        layer.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
    }
    let check = |project: &IndexedProject| {
        let rows = [
            ("callees", json!({"symbol":"caller"})),
            ("search", json!({"query":"target"})),
            ("node-symbol", json!({"symbol":"target"})),
            ("node-code", json!({"symbol":"target", "includeCode":true})),
            ("explore", json!({"query":"target"})),
        ];
        let mut failures = Vec::new();
        for (name, args) in rows {
            let result = text_answer(project, name, &args);
            let text = &result.content[0].text;
            let index = if overlay { "\nIndex: no revision write 1\nIndex: no revision write 1" } else { "\nIndex: no revision write 1" };
            let ok = match detail {
                Some(detail) => text.ends_with(&format!("\n\nMay be missing edges: {detail}{index}")),
                None => !text.contains("May be missing edges:") && text.ends_with(&format!("\n{index}")),
            };
            if result.is_error || !ok {
                failures.push(format!("{name}: {text:?}"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    };
    if overlay {
        let handle = open_indexed_project_over(&layer_dir.path, &[repo.root().to_path_buf()]).unwrap();
        with_indexed_project(handle.as_ref(), check).unwrap();
    } else {
        check(&repo.project());
    }
}

mod zit_pending_index_text_answers {
    use super::*;

    macro_rules! rows {
        ($($name:ident: $count:literal, $marked:literal, $resolved:literal, $overlay:literal, $detail:expr);+ $(;)?) => {
            $(#[test] fn $name() { check_pending_text_answers($count, $marked, $resolved, $overlay, $detail); })+
        };
    }
    rows!(
        clear_mark_singular: 1, false, false, false, Some("the index's last build or sync did not finish, and a sync is finishing it: 1 reference waits for resolution");
        marked_plural: 2, true, false, false, Some("the index's last build or sync did not finish, and a sync is finishing it: 2 references wait for resolution");
        clear_mark_thousands: 1000, false, false, false, Some("the index's last build or sync did not finish, and a sync is finishing it: 1,000 references wait for resolution");
        overlay_base_pending: 1, false, false, true, Some("the index's last build or sync did not finish, and a sync is finishing it: 1 reference waits for resolution");
        resolved_mark_clear: 1, false, true, false, None;
    );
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
                    completeness == Some(&json!({"complete":false,"reasons":[{"kind":"incomplete-index","detail":DETAIL}]}))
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
fn zit_pending_index_json_answers() {
    let repo = IndexedRepo::new("pending-json", &[("src/lib.rs", SOURCE)]);
    let writer = Store::open_writer(&database_path(repo.root())).unwrap();
    insert_pending(&writer, 1);
    writer.close().unwrap();
    let result = handle_callers(&repo.project(), json!({"symbol":"target", "format":"json"}).as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    let value: Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert!(value["completeness"]["reasons"].as_array().unwrap().contains(&json!({
        "kind": "incomplete-index",
        "detail": "the index's last build or sync did not finish, and a sync is finishing it: 1 reference waits for resolution"
    })), "{value}");
}

#[test]
fn zit_pending_index_orphans_answers() {
    let repo = BlastRepo::new("pending-orphans");
    repo.write("src/base.rs", "pub fn base() {}\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", SOURCE);
    repo.commit("add symbols");
    repo.index();
    let writer = Store::open_writer(&database_path(&repo.root)).unwrap();
    insert_pending(&writer, 1);
    assert_eq!(writer.counts().unwrap().pending_references, 1);
    writer.close().unwrap();
    let project = repo.project();
    let detail = "the index's last build or sync did not finish, and a sync is finishing it: 1 reference waits for resolution";
    let mut failures = Vec::new();
    for (name, args) in [
        ("text", json!({"base":"base"})),
        ("json", json!({"base":"base", "format":"json"})),
    ] {
        let result = handle_orphans(&project, args.as_object().unwrap(), None);
        let text = &result.content[0].text;
        let ok = if name == "text" {
            text.lines().any(|line| line.starts_with("May be missing edges:") && line.contains(detail))
        } else {
            serde_json::from_str::<Value>(text).is_ok_and(|value| {
                value["completeness"]["reasons"].as_array().is_some_and(|reasons| {
                    reasons.contains(&json!({"kind":"incomplete-index", "detail":detail}))
                })
            })
        };
        if result.is_error || !ok {
            failures.push(format!("{name}: {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn zit_pending_index_catch_up_guidance() {
    let repo = IndexedRepo::new("pending-guidance", &[("src/lib.rs", SOURCE)]);
    let overlay = TempDir::new("pending-guidance-layer");
    let base = Store::open_reader(&database_path(repo.root())).unwrap();
    let caller = base.nodes_by_name("caller").unwrap().remove(0).id;
    let layer = LayeredStore::create(&database_path(&overlay.path), Box::new(base)).unwrap();
    let references = pending_references(caller, 1);
    layer.finish_index_job(&StoreBatch { references: &references, ..StoreBatch::default() }, &[], 0).unwrap();
    drop(layer);
    let writer = Store::open_writer(&database_path(repo.root())).unwrap();
    insert_pending(&writer, 1);
    assert_eq!(writer.counts().unwrap().pending_references, 1);
    writer.begin_index_job(1000).unwrap();
    writer.close().unwrap();
    let handle = open_indexed_project_over(&overlay.path, &[repo.root().to_path_buf()]).unwrap();
    let result = with_indexed_project(handle.as_ref(), |project| {
        handle_callers(project, json!({"symbol":"target"}).as_object().unwrap(), None)
    }).unwrap();
    assert!(!result.is_error, "{:?}", result.content);
    let folder = overlay.path.canonicalize().unwrap().display().to_string();
    let line = format!("May be missing edges: the index's last build or sync did not finish, and a sync is finishing it; query not run: the index layer for {folder} is being brought up to date over its base's new revision");
    assert!(result.content[0].text.lines().any(|actual| actual == line), "{}", result.content[0].text);
}

fn check_pending_unsettled(json_format: bool) {
    let repo = IndexedRepo::new("pending-unsettled", &[("src/lib.rs", SOURCE)]);
    let writer = Store::open_writer(&database_path(repo.root())).unwrap();
    insert_pending(&writer, 1);
    let project = repo.project();
    let mut calls = 0;
    let (outcome, stale, moved, pending) = read_moved_caught_up(&project, true, None, |_| {
        calls += 1;
        writer.write_batch_with_metadata(&StoreBatch::default(), &[], 1000).unwrap();
        OneStateAnswer::Answer { body: "must not appear".into(), tail: String::new(), completeness: None, used: vec![] }
    }).unwrap();
    assert_eq!(calls, 3);
    assert!(matches!(&outcome, ::store::StateRead::Unsettled { .. }));
    let result = if json_format {
        one_state_json_with_folder(outcome, &stale, moved.as_ref(), Some(pending))
    } else {
        one_state_text_with_folder(outcome, &stale, moved.as_ref(), Some(pending))
    };
    assert!(!result.is_error, "{:?}", result.content);
    let answer = &result.content[0].text;
    if json_format {
        let value: Value = serde_json::from_str(answer).unwrap();
        assert_eq!(value["completeness"]["reasons"], json!([
            {"kind":"cut-short", "detail":"cut short by the index changing during all 3 reads"},
            {"kind":"incomplete-index", "detail":"the index's last build or sync did not finish, and a sync is finishing it: 1 reference waits for resolution"}
        ]));
    } else {
        assert_eq!(answer.lines().next().unwrap(), "May be missing edges: cut short by the index changing during all 3 reads; the index's last build or sync did not finish, and a sync is finishing it: 1 reference waits for resolution");
    }
    assert_eq!(pending, 1);
}

mod zit_pending_index_unsettled_answers {
    use super::*;
    #[test]
    fn text() { check_pending_unsettled(false); }
    #[test]
    fn json() { check_pending_unsettled(true); }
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
    for (held, ending) in [
        (false, "\n\nIndex: no revision write 1"),
        (true, "\n\nMay be missing edges: the index's last build or sync did not finish, and a sync is finishing it\nIndex: no revision write 1"),
    ] {
        if held {
            Store::open_writer(&database_path(&repo.root)).unwrap().begin_index_job(1000).unwrap();
        }
        let result = ::cli::registry::tool_registry().get("blast").unwrap().call(&call).unwrap();
        assert!(!result.is_error, "held={held}: {:?}", result.content);
        assert_eq!(result.content.len(), 1, "held={held}");
        assert_eq!(result.content[0].text, format!("{prefix}{ending}"), "held={held}");
    }
}
