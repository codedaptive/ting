// codechi:test rit
//! Xiu tool-form commands answered by the machine server against a real index.
use crate::index_state_masked::masked_json;
use crate::process_slot::process_slot;
use crate::cli_server::{started, Server};
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;
use std::process::Stdio;

fn fixture() -> ::shared::test_support::TempDir {
    let dir = ::shared::test_support::TempDir::new("cli-xiu-commands");
    let root = dir.path.as_path();
    ::shared::test_repo::git(root, &["init", "-q"]);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src/a.ts"), "export function alpha() { return 1; }\nexport function beta() {}\n").unwrap();
    std::fs::write(root.join("notes.txt"), "not indexed\n").unwrap();
    ::shared::test_repo::git(root, &["add", "-A"]);
    ::shared::test_repo::git(root, &["commit", "-q", "-m", "base"]);
    let built = ::index::build_project_index(
        root,
        &::store::location::database_path(root),
        &::index::IndexOptions { threads: 1, files: Some(&::source_files::DiskFileSource), ..::index::IndexOptions::default() },
        std::time::Duration::ZERO,
        &mut |_| {},
        None,
    ).unwrap();
    assert!(built.success, "{built:?}");
    dir
}

fn settled_server(root: &Path) -> Server {
    let server = Server::outside_root();
    let output = started(&server, root, root, &["suspects", "-p", root.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    server
}

fn run(server: &Server, root: &Path, args: &[&str]) -> String {
    let output = server.command(root).args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let body = stdout.strip_suffix('\n').expect("one final newline");
    assert!(!body.ends_with('\n'), "{stdout:?}");
    let _: Value = serde_json::from_str(body).unwrap();
    stdout
}

fn run_with_stdin(server: &Server, root: &Path, args: &[&str], content: &[u8]) -> String {
    let mut child = server.command(root).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    if let Err(e) = child.stdin.take().unwrap().write_all(content) {
        // If the command has already exited when this write runs, it fails with BrokenPipe; its output is checked.
        assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "stdin write: {e}");
    }
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

fn symbol_case(command: &str, operand: &str, tool: &str, args: Value, expected: &str) {
    let _slot = process_slot(false);
    let fixture = fixture();
    let root = fixture.path.as_path();
    let server = settled_server(root);
    let projects = ::tool_support::registry::index_root_fixture_tests::open_table();
    let call = ::tool_support::registry::index_root_fixture_tests::wire_call(root, root, args, &projects);
    let registry = ::cli::registry::tool_registry();
    let mcp = registry.get(tool).unwrap().call(&call).unwrap();
    assert!(!mcp.is_error, "{mcp:?}");
    let path = root.join("src");
    let path = path.to_str().unwrap();
    let output = run(&server, root, &[command, operand, "-p", path, "--json"]);
    assert_eq!(masked_json(&output), masked_json(&mcp.content[0].text));
    let value: Value = serde_json::from_str(&output).unwrap();
    match expected {
        "symbol" => {
            assert_eq!(value["file"], "src/a.ts");
            assert_eq!(value["name"], "alpha");
            assert!(value["source"].as_str().unwrap().contains("return 1"));
        }
        "missing" => {
            assert_eq!(value["candidates"], json!([]));
            assert!(value["not_found"].as_str().unwrap().contains("missing_xiu_symbol"));
        }
        "file" => {
            assert_eq!(value["file"], "src/a.ts");
            let symbols = value["symbols"].as_array().unwrap();
            let names: Vec<_> = symbols.iter().map(|symbol| symbol["name"].as_str().unwrap()).collect();
            assert_eq!(names, ["alpha", "beta"]);
        }
        _ => unreachable!(),
    }
}

macro_rules! cases {
    ($($name:ident: ($command:expr, $operand:expr, $tool:expr, $args:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { symbol_case($command, $operand, $tool, $args, $expected); })+
    };
}
cases! {
    zit_xiu_symbol_by_name: ("symbol", "alpha", "symbol", json!({"symbol": "alpha"}), "symbol"),
    zit_xiu_symbol_by_id: ("symbol", "src/a.ts::alpha", "symbol", json!({"symbol": "src/a.ts::alpha"}), "symbol"),
    zit_xiu_symbol_not_found: ("symbol", "missing_xiu_symbol", "symbol", json!({"symbol": "missing_xiu_symbol"}), "missing"),
    zit_xiu_symbols_in_file: ("symbols-in", "src/a.ts", "symbols_in", json!({"file": "src/a.ts"}), "file"),
}

#[test]
fn zit_xiu_parse_check_reports_stdin_content() {
    let _slot = process_slot(false);
    let fixture = fixture();
    let root = fixture.path.as_path();
    let server = settled_server(root);
    let path = "src/a.ts";
    for (content, parses) in [("export function ok() {}\n", true), ("export function (\n", false)] {
        let args = json!({"projectPath": root.to_str().unwrap(), "path": path, "content": content}).to_string();
        let mcp = run(&server, root, &["botlink", "call", "parse_check", &args]);
        let mcp: Value = serde_json::from_str(&mcp).unwrap();
        let output = run_with_stdin(&server, root, &["parse-check", path, "--json"], content.as_bytes());
        assert_eq!(masked_json(&output), masked_json(mcp["content"][0]["text"].as_str().unwrap()), "{content:?}");
        let value: Value = serde_json::from_str(&output).unwrap();
        let text = run_with_stdin(&server, root, &["parse-check", path], content.as_bytes());
        if parses {
            assert_eq!(value, json!({"parses": true}));
            assert_eq!(text, "src/a.ts  parses\n");
        } else {
            assert_eq!(value["parses"], false);
            let errors = value["errors"].as_array().unwrap();
            assert!(!errors.is_empty());
            let mut lines = text.lines();
            assert_eq!(lines.next(), Some("src/a.ts  does not parse"));
            assert!(lines.next().unwrap().starts_with(&format!("  {}:{}  ", errors[0]["line"], errors[0]["col"])));
        }
    }
}

#[test]
fn zit_xiu_changed_accepts_indexed_paths_and_refuses_others() {
    let _slot = process_slot(false);
    let fixture = fixture();
    let root = fixture.path.as_path();
    let server = settled_server(root);
    let output = run(&server, root, &["changed", "src/a.ts", "notes.txt", "--json"]);
    let value: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(value["accepted"], json!(["src/a.ts"]));
    // The Tessera wording is accepted until the tools lane changes its refusal wording to Ting.
    let refused = |reason: &str| json!([{"path": "notes.txt", "reason": reason}]);
    assert!(
        [refused("Tessera does not index this kind of file."), refused("Ting does not index this kind of file.")]
            .contains(&value["refused"]),
        "refused: {}",
        value["refused"]
    );
    assert_eq!(value["changed"], 0);
    // Every JSON answer ends with its `indexState` (server spec rule 53); `staleFiles` would follow only for a stale
    // accepted file, and `src/a.ts` was just re-read.
    let keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, ["accepted", "refused", "changed", "indexState"]);
    let layers = value["indexState"].as_array().unwrap();
    assert_eq!(layers.len(), 1, "{value}");
    assert!(layers[0]["folder"].as_str().unwrap().ends_with(root.to_str().unwrap()), "{value}");
    assert!(layers[0]["writes"].is_u64(), "{value}");
    let args = json!({"projectPath": root.to_str().unwrap(), "paths": ["src/a.ts", "notes.txt"]}).to_string();
    let mcp = run(&server, root, &["botlink", "call", "changed", &args]);
    let mcp: Value = serde_json::from_str(&mcp).unwrap();
    assert_eq!(masked_json(&output), masked_json(mcp["content"][0]["text"].as_str().unwrap()));
}
