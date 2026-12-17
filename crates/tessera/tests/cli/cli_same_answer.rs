// codechi:test rit
//! CLI completeness, state and uncertainty answers through the machine server: `callers`, `callees`, `impact` and
//! `orphans` compared with the MCP tools, `implementations` and `affected` checked on their own. A test whose
//! answers could race a catch-up primes its server with `suspects`, a tool-form call that has the builder hold the
//! root, and reads answers after the builder's catch-up-end line for it (`settled_server`).
use crate::index_state_masked::{masked, masked_json};
use crate::process_slot::process_slot;
use crate::cli_server::{started, Server};
use crate::settle_index::settle_index;
use ::shared::{Edge, EdgeKind, Language, NodeKind};
use ::tool_nav::handlers::callees::handle_callees;
use ::tool_nav::handlers::callers::handle_callers;
use ::tool_orphans::handlers::orphans::handle_orphans;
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
        file.content_hash = ::source_files::hash_content(source);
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

#[test]
#[cfg(unix)]
fn zit_cli_orphans_gives_the_mcp_orphans_answer() {
    let _slot = process_slot(false);
    let dir = ::shared::test_support::TempDir::new("cli-orphans-same-answer");
    let root = dir.path.as_path();
    ::shared::test_repo::git(root, &["init", "-q"]);
    std::fs::write(root.join("lib.ts"), "export function original() {}\n").unwrap();
    ::shared::test_repo::git(root, &["add", "-A"]);
    ::shared::test_repo::git(root, &["commit", "-q", "-m", "base"]);
    ::shared::test_repo::git(root, &["tag", "base"]);
    std::fs::write(
        root.join("lib.ts"),
        "export function original() {}\nexport function lonelyNew() {}\n",
    ).unwrap();
    ::shared::test_repo::git(root, &["commit", "-q", "-am", "new symbol"]);
    let built = ::index::build_project_index(
        root,
        &::store::location::database_path(root),
        &::index::IndexOptions { threads: 1, ..Default::default() },
        std::time::Duration::ZERO,
        &mut |_| {},
        None,
    ).unwrap();
    assert!(built.success, "{built:?}");
    let server = settled_server(root);
    let project = IndexedProject::open(root).unwrap();
    for (format, flags) in [("text", vec![]), ("json", vec!["--json"])] {
        let args = json!({"base": "base", "format": format});
        let mcp = handle_orphans(&project, args.as_object().unwrap(), None);
        assert!(!mcp.is_error, "{mcp:?}");
        let mut cli_args = vec!["orphans", "--base", "base"];
        cli_args.extend(flags);
        let cli = run(&server, root, &cli_args);
        if format == "json" {
            let expected = masked_json(&mcp.content[0].text);
            assert_eq!(masked_json(&cli), expected);
            assert!(expected["orphans"].as_array().unwrap().iter()
                .any(|entry| entry["name"] == "lonelyNew"));
            assert!(expected["completeness"].is_object());
        } else {
            assert_eq!(masked(&cli).trim(), masked(&mcp.content[0].text).trim());
            assert!(cli.contains("lonelyNew"));
            assert_eq!(completeness_line(&cli), completeness_line(&mcp.content[0].text));
        }
    }
}

fn has_name_only(value: &Value) -> bool {
    value["completeness"]["reasons"].as_array().unwrap().iter().any(|reason| reason["kind"] == "name-only")
}

#[test]
fn zit_cli_callees_gives_the_mcp_state_footer() {
    let _slot = process_slot(false);
    let project = fixture();
    // Settled: its first `callees` would otherwise hold the root and race the catch-up it queues.
    let server = settled_server(project.root());
    let args = json!({"symbol": "alpha"});
    let mcp = handle_callees(&project.open(), args.as_object().unwrap(), None);
    assert!(!mcp.is_error, "{mcp:?}");
    let cli = run(&server, project.root(), &["callees", "alpha"]);
    assert!(!cli.lines().any(|line| {
        line == "Complete." || line.starts_with("May be missing edges: ")
    }), "{cli}");
    let end = cli.rsplit_once("\n\n").unwrap().1;
    let mcp_end = mcp.content[0].text.rsplit_once("\n\n").unwrap().1;
    assert_eq!(masked(end).trim(), masked(mcp_end).trim());
    assert!(end.lines().any(|line| line.starts_with("Index: ")), "{cli}");
    assert!(end.lines().all(|line| {
        line.starts_with("Stale: ") || line.starts_with("Index: ")
    }), "{cli}");
    let cli_json = run(&server, project.root(), &["callees", "alpha", "-j"]);
    let value: Value = serde_json::from_str(&cli_json).unwrap();
    assert!(!value["indexState"].as_array().unwrap().is_empty(), "{value}");
    let impact_args = json!({"symbol": "alpha", "format": "json"});
    let state_answer = handle_impact(&project.open(), impact_args.as_object().unwrap(), None);
    assert!(!state_answer.is_error, "{state_answer:?}");
    let mcp_state: Value = serde_json::from_str(&state_answer.content[0].text).unwrap();
    assert_eq!(value["indexState"], mcp_state["indexState"]);

    let missing = run(&server, project.root(), &["callees", "missing_symbol"]);
    let (message, end) = missing.split_once("\n\n").unwrap();
    assert!(message.contains("not found"), "{missing}");
    assert!(end.starts_with("Index: "), "{missing}");
    let missing_json = run(&server, project.root(), &["callees", "missing_symbol", "-j"]);
    let value: Value = serde_json::from_str(&missing_json).unwrap();
    assert_eq!(value["message"], message);
    assert_eq!(value["indexState"], mcp_state["indexState"]);
    assert_eq!(value.as_object().unwrap().len(), 2, "{value}");
}

#[test]
fn zit_cli_callers_missing_symbol_is_json() {
    let _slot = process_slot(false);
    let project = fixture();
    // Settled, so the catch-up's unfinished mark is not in the answer's state.
    let server = settled_server(project.root());
    let output = run(&server, project.root(), &["callers", "missing_symbol", "-j"]);
    let value: Value = serde_json::from_str(&output).unwrap();
    let keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, ["message", "completeness", "indexState"], "{value}");
    assert!(value["message"].as_str().unwrap().contains("not found"), "{value}");
    // Rule 46 on this fixture: no reference named the symbol, no file failed to parse, the index
    // settled and the not-found answer uses no file, so no reason applies.
    assert_eq!(value["completeness"], json!({"complete": true, "reasons": []}), "{value}");
    let layers = value["indexState"].as_array().unwrap();
    assert!(!layers.is_empty(), "{value}");
    for layer in layers {
        let keys: Vec<&str> = layer.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, ["folder", "revision", "writes"], "{layer}");
        assert!(layer["writes"].is_u64(), "{layer}");
    }
}

#[test]
fn zit_cli_implementations_missing_symbol_has_index_footer() {
    let _slot = process_slot(false);
    let project = fixture();
    let server = Server::outside_root();
    let output = run(&server, project.root(), &["implementations", "missing_symbol"]);
    let (line, footer) = output.split_once("\n\n").unwrap();
    assert!(line.contains("not found"), "{output}");
    assert!(footer.starts_with("Index: "), "{output}");
    assert!(footer.ends_with('\n'), "{output}");
    let output = run(&server, project.root(), &["implementations", "missing_symbol", "--json"]);
    let value: Value = serde_json::from_str(&output).unwrap();
    assert!(value["message"].as_str().unwrap().contains("not found"), "{value}");
    assert!(!value["indexState"].as_array().unwrap().is_empty(), "{value}");
    assert_eq!(value.as_object().unwrap().len(), 2, "{value}");
}

#[test]
fn zit_cli_callers_gives_the_mcp_callers_completeness() {
    let _slot = process_slot(false);
    let project = fixture();
    let server = settled_server(project.root());
    let args = json!({"symbol": "beta"});
    let mcp = handle_callers(&project.open(), args.as_object().unwrap(), None);
    assert!(!mcp.is_error, "{mcp:?}");
    let expected = completeness_line(&mcp.content[0].text);
    let text = run(&server, project.root(), &["callers", "beta"]);
    assert_footer(&text);
    assert_eq!(completeness_line(&text), expected);

    let output = run(&server, project.root(), &["callers", "beta", "--json"]);
    let value: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(value["completeness"]["complete"], false);
    assert!(has_name_only(&value), "{value}");
    let details: Vec<_> = value["completeness"]["reasons"].as_array().unwrap().iter()
        .map(|reason| reason["detail"].as_str().unwrap()).collect();
    assert_eq!(format!("May be missing edges: {}", details.join("; ")), expected);
    assert!(!value["indexState"].as_array().unwrap().is_empty());
    assert!(value.get("staleFiles").is_none());
    let keys: Vec<_> = output.lines().filter_map(|line| line.strip_prefix("  \"")?.split_once('\"').map(|(key, _)| key)).collect();
    assert!(keys.ends_with(&["completeness", "indexState"]), "{output}");
}

#[test]
fn zit_cli_impact_gives_the_mcp_impact_answer() {
    let _slot = process_slot(false);
    let project = fixture();
    let server = settled_server(project.root());
    let args = json!({"symbol": "beta", "format": "json", "depth": 2});
    let mcp = handle_impact(&project.open(), args.as_object().unwrap(), None);
    assert!(!mcp.is_error, "{mcp:?}");
    let output = run(&server, project.root(), &["impact", "beta", "--depth", "2", "--json"]);
    assert_eq!(masked_json(&output), masked_json(&mcp.content[0].text));
    let value: Value = serde_json::from_str(&output).unwrap();
    assert!(!value["indexState"].as_array().unwrap().is_empty());
    let alpha = value["affected"].as_array().unwrap().iter().find(|entry| entry["name"] == "alpha").unwrap();
    assert_eq!(alpha["uncertainPath"], true);
    let edge = value["definitions"][0]["edges"].as_array().unwrap().iter().find(|edge| edge["source"] == "alpha").unwrap();
    assert_eq!(edge["confidence"], 0.5);
    assert_eq!(edge["nameOnly"], true);

    let args = json!({"symbol": "beta", "depth": 2});
    let mcp = handle_impact(&project.open(), args.as_object().unwrap(), None);
    assert!(!mcp.is_error, "{mcp:?}");
    let text = run(&server, project.root(), &["impact", "beta", "--depth", "2"]);
    assert!(text.starts_with("\nImpact of changing \"beta\""), "{text:?}");
    assert!(text.lines().any(|line| line.contains("alpha") && line.contains(" [reached only through uncertain edges]")), "{text:?}");
    assert_footer(&text);
    assert_eq!(completeness_line(&text), completeness_line(&mcp.content[0].text));

    let nan_json = run(&server, project.root(), &["impact", "beta", "--depth", "abc", "-j"]);
    let args = json!({"symbol": "beta", "format": "json", "depth": 2});
    let expected = handle_impact(&project.open(), args.as_object().unwrap(), None);
    assert!(!expected.is_error, "{expected:?}");
    assert_eq!(masked_json(&nan_json), masked_json(&expected.content[0].text));
    let value: Value = serde_json::from_str(&nan_json).unwrap();
    let mut entries: Vec<_> = value["affected"].as_array().unwrap().iter()
        .map(|v| (v["name"].as_str().unwrap(), v["filePath"].as_str().unwrap()))
        .collect();
    entries.sort_unstable();
    assert_eq!(entries, [
        ("alpha", "src/a.ts"), ("beta", "src/b.ts"), ("test_beta", "src/b.test.ts"),
    ]);
    let nan_text = run(&server, project.root(), &["impact", "beta", "--depth", "abc"]);
    let mut text_entries = Vec::new();
    let mut file = "";
    for line in nan_text.lines() {
        if line.starts_with("src/") {
            file = line;
        }
        if let Some(rest) = line.strip_prefix("  function    ") {
            text_entries.push((rest.split(':').next().unwrap(), file));
        }
    }
    text_entries.sort_unstable();
    assert_eq!(text_entries, entries);
}

#[test]
fn zit_cli_affected_says_its_basis_completeness_and_marks() {
    let _slot = process_slot(false);
    let project = fixture();
    let server = settled_server(project.root());
    let text = run(&server, project.root(), &["affected", "src/b.ts"]);
    assert_eq!(text.lines().next().unwrap(), "Tests reached through the code graph, not tests shown to cover the change.");
    assert!(text.lines().any(|line| line.contains("src/b.test.ts") && line.contains(" [reached only through uncertain edges]")), "{text:?}");
    assert_footer(&text);

    let output = run(&server, project.root(), &["affected", "src/b.ts", "--json"]);
    let value: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(value["basis"], "graph-reachability");
    assert_eq!(value["completeness"]["complete"], false);
    assert!(has_name_only(&value), "{value}");
    assert!(!value["indexState"].as_array().unwrap().is_empty());
    assert_eq!(value["affectedTests"], json!(["src/b.test.ts"]));
    assert_eq!(value["uncertainTests"], json!(["src/b.test.ts"]));
    let keys: Vec<_> = value.as_object().unwrap().keys().map(String::as_str).collect();
    let affected = keys.iter().position(|key| *key == "affectedTests").unwrap();
    assert_eq!(keys[affected + 1], "uncertainTests");
    let output = server.command(project.root())
        .args(["affected", "src/b.ts", "--quiet"])
        .output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "src/b.test.ts\n");
    let stderr = String::from_utf8(output.stderr).unwrap();
    let lines: Vec<_> = stderr.lines().collect();
    assert_eq!(lines[0], "Reached only through uncertain edges: src/b.test.ts");
    assert_eq!(lines[1], completeness_line(&text));
    assert!(lines[2].starts_with("Index: "), "{stderr}");
    assert_eq!(lines.len(), 3, "{stderr}");

    let output = run(&server, project.root(), &["affected", "src/a.ts", "--json"]);
    let value: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(value["affectedTests"], json!([]));
    assert!(value.get("uncertainTests").is_none(), "{value}");
}
