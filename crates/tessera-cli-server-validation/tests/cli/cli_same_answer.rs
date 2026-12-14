//! CLI completeness, state and uncertainty answers through the machine server: `callers`, `callees`, `impact` and
//! `orphans` compared with the MCP tools, `implementations` and `affected` checked on their own. A test whose
//! answers could race a catch-up primes its server with `suspects`, a tool-form call that has the builder hold the
//! root, and reads answers after the builder's catch-up-end line for it (`settled_server`).
mod orphans;
pub(crate) use orphans::*;
mod symbols;
pub(crate) use symbols::*;
mod changes;
pub(crate) use changes::*;

use crate::index_state_masked::{masked, masked_json};
use crate::process_slot::process_slot;
use crate::cli_server::{started, Server};
use crate::settle_index::settle_index;
use ::shared::{Edge, EdgeKind, Language, NodeKind};
use ::tool_nav::handlers::callees::handle_callees;
use ::tool_nav::handlers::callers::handle_callers;
use ::cli_registry::tool_registry::orphans::handle_orphans;
use ::tool_support::project::IndexedProject;
use ::tool_nav::handlers::impact::handle_impact;
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::test_project::{file_record, TestProject};
use serde_json::{json, Value};
use std::path::Path;

fn fixture() -> TestProject {
    let sources = [
        ("src/a.ts", "export function alpha() { beta(); }\n"),
        ("src/b.ts", "export function beta() {}\n"),
        ("src/b.test.ts", "test('beta', () => beta());\n"),
    ];
    let files = sources.map(|(path, source)| {
        let mut file = file_record(path, Language::Typescript, 1);
        file.content_hash = ::source_model::hash_content(source);
        file.size = source.len() as u64;
        file
    });
    let nodes = [
        symbol("alpha", NodeKind::Function, "alpha", "src/a.ts", 1),
        symbol("beta", NodeKind::Function, "beta", "src/b.ts", 1),
        symbol("test_beta", NodeKind::Function, "test_beta", "src/b.test.ts", 1),
    ].map(|mut node| { node.language = Language::Typescript; node });
    let edges: Vec<Edge> = ["alpha", "test_beta"].into_iter().map(|source| Edge {
        source: source.into(), target: "beta".into(), kind: EdgeKind::Calls,
        metadata: Some(json!({"resolvedBy": "fuzzy", "confidence": 0.5}).as_object().unwrap().clone()),
        line: Some(1), column: None, provenance: None,
    }).collect();
    let project = TestProject::with_rows("cli-same-answer", &nodes, &edges, &files, true);
    for (path, source) in sources {
        let path = project.root().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, source).unwrap();
    }
    settle_index(project.root());
    project
}

/// A machine server started on `root` by a `suspects -p <root>` call, a tool-form call that has its builder hold the
/// root, returned once the catch-up that hold queued has ended (`started`), so the CLI answers and the in-process MCP
/// answers that follow read a settled index.
fn settled_server(root: &Path) -> Server {
    let server = Server::outside_root();
    started(&server, root, root, &["suspects", "-p", root.to_str().unwrap()]);
    server
}

fn run(server: &Server, root: &Path, args: &[&str]) -> String {
    let output = server.command(root).args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

fn completeness_line(text: &str) -> &str {
    text.lines().find(|line| *line == "Complete." || line.starts_with("May be missing edges: ")).unwrap()
}

fn assert_footer(text: &str) {
    let line = completeness_line(text);
    let (body, footer) = text.split_once(&format!("\n\n{line}\n")).unwrap();
    assert!(!body.ends_with('\n'), "more than one blank line before footer: {text:?}");
    assert!(text.ends_with('\n'), "{text:?}");
    let states: Vec<_> = footer.lines().collect();
    assert!(!states.is_empty(), "{text:?}");
    for state in states {
        let (revision, writes) = state.strip_prefix("Index: ").unwrap().rsplit_once(" write ").unwrap();
        assert!(!revision.is_empty());
        writes.parse::<u64>().unwrap();
    }
}

fn has_name_only(value: &Value) -> bool {
    value["completeness"]["reasons"].as_array().unwrap().iter().any(|reason| reason["kind"] == "name-only")
}
