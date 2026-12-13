//! Answers without their own completeness report an interrupted index job; empty and not-found answers are rows too,
//! and the empty blast answer has its own case. Module-path and imports rows live in
//! `tool-parse-check`'s `xiu_incomplete_index_answers.rs`; changed rows live in `tool-changed`'s `xiu_changed.rs`.

use std::sync::Arc;

use serde_json::{json, Value};
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::{OpenProjects, ProjectOpener};
use ::server_core::protocol::{ToolCall, ToolResult};
use ::store::{location::database_path, Store};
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

const DETAIL: &str = "the index's last build or sync did not finish";
const SOURCE: &str = "pub fn target() { let marker = 7; }\npub fn caller() { target(); }\n";

fn text_answer(project: &IndexedProject, name: &str, args: &Value) -> ToolResult {
    let args = args.as_object().unwrap();
    match name {
        "status" => handle_status(project, args, None),
        "files" => handle_files(project, args, None),
        "search" => handle_search(project, args, None),
        "grep" => handle_grep(project, args, None),
        "explore" => handle_explore(project, args, None),
        "node-symbol" | "node-file" => handle_node(project, args, None),
        "callees" => handle_callees(project, args, None),
        _ => unreachable!(),
    }
}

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

mod json;
use json::*;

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
        (true, "\n\nMay be missing edges: the index's last build or sync did not finish\nIndex: no revision write 1"),
    ] {
        if held {
            Store::open_writer(&database_path(&repo.root)).unwrap().begin_index_job(1000).unwrap();
        }
        let result = ::cli_registry::tool_registry().get("blast").unwrap().call(&call).unwrap();
        assert!(!result.is_error, "held={held}: {:?}", result.content);
        assert_eq!(result.content.len(), 1, "held={held}");
        assert_eq!(result.content[0].text, format!("{prefix}{ending}"), "held={held}");
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        zit_incomplete_index_text_answers,
        zit_incomplete_index_json_answers,
        zit_held_job_empty_blast_carries_incomplete_index,
    );
}
