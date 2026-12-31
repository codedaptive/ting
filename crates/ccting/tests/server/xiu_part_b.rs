// codechi:test rit
//! Xiu's reference and reach commands agree with the registered MCP tools.
use crate::cli_server::{started, Server};
use crate::index_state_masked::masked_json;
use crate::process_slot::process_slot;
use crate::xiu_fixture::fixture;
use serde_json::{json, Value};
use std::path::Path;

pub(super) fn server(root: &Path) -> Server {
    let server = Server::outside_root();
    let output = started(
        &server,
        root,
        root,
        &["suspects", "-p", root.to_str().unwrap()],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    server
}

/// Returns (parsed JSON, text) of one Xiu command after checking the CLI JSON equals the MCP tool's (masked), the text
/// has no `Stale:` line, and the text ends with one `Index: <revision> write <writes>` line per JSON `indexState`
/// entry (`no revision` when the revision is null or empty; SPEC-ting-server rule 53).
pub(super) fn answers(
    server: &Server,
    root: &Path,
    tool: &str,
    args: Value,
    words: &[&str],
) -> (Value, String) {
    let projects = ::tool_support::registry::index_root_fixture_tests::open_table();
    let call =
        ::tool_support::registry::index_root_fixture_tests::wire_call(root, root, args, &projects);
    let registry = ::cli::registry::tool_registry();
    let mcp = registry.get(tool).unwrap().call(&call).unwrap();
    assert!(!mcp.is_error, "{mcp:?}");
    let run = |json: bool| {
        let mut command = server.command(root);
        command.args(words).args(["-p", root.to_str().unwrap()]);
        if json {
            command.arg("--json");
        }
        let output = command.output().unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    };
    let json = run(true);
    assert_eq!(masked_json(&json), masked_json(&mcp.content[0].text));
    let value: Value = serde_json::from_str(&json).unwrap();
    let text = run(false);
    let states = value["indexState"].as_array().unwrap();
    assert!(!states.is_empty());
    let expected: Vec<String> = states
        .iter()
        .map(|state| {
            let revision = state["revision"]
                .as_str()
                .filter(|r| !r.is_empty())
                .unwrap_or("no revision");
            format!(
                "Index: {revision} write {}",
                state["writes"].as_u64().unwrap()
            )
        })
        .collect();
    assert!(text.lines().all(|line| !line.starts_with("Stale: ")));
    assert_eq!(
        text.lines().rev().take(states.len()).collect::<Vec<_>>(),
        expected
            .iter()
            .rev()
            .map(String::as_str)
            .collect::<Vec<_>>()
    );
    (value, text)
}

/// The completeness JSON and text line for a complete answer. `owner` calls `helper` in its own file and `bound` has no
/// callers, so theirs are complete; every `fixture(false)` file is Rust, so none is not-indexed (SPEC rule 46).
pub(super) fn complete() -> (Value, &'static str) {
    (json!({"complete": true, "reasons": []}), "Complete.")
}

/// The completeness JSON and text line for one name-only edge. `double(3)` in src/lib.rs binds to src/a.rs's `double`
/// by exact name: the resolver binds a `use`d name by import only when the `use` renames it
/// (match_rust_use_bound_name.rs:106-114, as the fork does), and SPEC rule 50 marks an exact-match call edge from
/// another file name-only.
pub(super) fn name_only() -> (Value, &'static str) {
    (
        json!({"complete": false, "reasons": [{"kind": "name-only", "detail": "1 edge bound by name only"}]}),
        "May be missing edges: 1 edge bound by name only",
    )
}

/// `None`: no `completeness` key and no completeness line. `Some((json, line))`: `completeness` equals `json`, and
/// `line` comes just before the `Index:` lines.
pub(super) fn assert_completeness(value: &Value, text: &str, expected: Option<(Value, &str)>) {
    let Some((json, line)) = expected else {
        assert!(value.get("completeness").is_none());
        assert!(text
            .lines()
            .all(|line| line != "Complete." && !line.starts_with("May be missing edges: ")));
        return;
    };
    assert_eq!(value["completeness"], json, "{value}");
    let count = value["indexState"].as_array().unwrap().len();
    assert_eq!(text.lines().rev().nth(count), Some(line));
}

fn missed(value: &Value, text: &str, symbol: &str) {
    assert_completeness(value, text, None);
    assert_eq!(value["candidates"], json!([]));
    assert!(value["not_found"].as_str().unwrap().contains(symbol));
    assert_eq!(text.lines().next(), value["not_found"].as_str());
}

fn references(symbol: &str, found: bool) {
    let _slot = process_slot(false);
    let fixture = fixture(false);
    let root = fixture.path.as_path();
    let server = server(root);
    let (value, text) = answers(
        &server,
        root,
        "references",
        json!({"symbol": symbol}),
        &["references", symbol],
    );
    if !found {
        missed(&value, &text, symbol);
        return;
    }
    assert_eq!(value["id"], "src/a.rs::double");
    let places = value["places"].as_array().unwrap();
    assert!(
        places
            .iter()
            .any(|p| p["file"] == "src/a.rs" && p["line"] == 1 && p["kind"] == "definition"),
        "{value}"
    );
    assert!(
        places.iter().any(|p| p["file"] == "src/lib.rs"
            && p["line"] == 4
            && p["kind"] == "use"
            && p["verified"] == false),
        "{value}"
    );
    let files = value["files"].as_array().unwrap();
    assert!(files.iter().any(|f| f["file"] == "src/a.rs"));
    assert!(files.iter().any(|f| f["file"] == "src/lib.rs"));
    assert_completeness(&value, &text, Some(name_only()));
    assert_eq!(text.lines().next(), Some("src/a.rs::double"));
    assert!(text.lines().any(|line| line == "Files:"));
}

fn reachable(symbol: &str, found: bool) {
    let _slot = process_slot(false);
    let fixture = fixture(false);
    let root = fixture.path.as_path();
    let server = server(root);
    let (value, text) = answers(
        &server,
        root,
        "reachable",
        json!({"symbol": symbol}),
        &["reachable", symbol],
    );
    if !found {
        missed(&value, &text, symbol);
        return;
    }
    assert_eq!(value["id"], "src/a.rs::double");
    assert_completeness(&value, &text, Some(name_only()));
    assert_eq!(value["reached"], true);
    assert!(
        value["by"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["id"] == "src/lib.rs::caller" && entry["kind"] == "call"),
        "{value}"
    );
    assert_eq!(text.lines().next(), Some("src/a.rs::double"));
    assert_eq!(text.lines().nth(1), Some("reached: true"));
}

fn orphaned_by(symbol: &str, found: bool) {
    let _slot = process_slot(false);
    let fixture = fixture(false);
    let root = fixture.path.as_path();
    let server = server(root);
    let (value, text) = answers(
        &server,
        root,
        "orphaned_by",
        json!({"symbols": [symbol]}),
        &["orphaned-by", symbol],
    );
    if !found {
        missed(&value, &text, symbol);
        assert!(value.get("orphaned").is_none());
        return;
    }
    assert_completeness(&value, &text, Some(complete()));
    assert_eq!(value["ids"], json!(["src/lib.rs::owner"]));
    assert!(
        value["orphaned"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["id"] == "src/lib.rs::helper"),
        "{value}"
    );
    assert_eq!(text.lines().next(), Some("Set:"));
    assert_eq!(text.lines().nth(1), Some("  src/lib.rs::owner"));
}

macro_rules! rows {
    ($runner:ident; $($name:ident: ($symbol:expr, $found:expr)),+ $(,)?) => {
        $(#[test] fn $name() { $runner($symbol, $found); })+
    };
}
rows!(references; zit_references_found: ("double", true), zit_references_missing: ("missing_xiu_symbol", false));
rows!(reachable; zit_reachable_found: ("double", true), zit_reachable_missing: ("missing_xiu_symbol", false));
rows!(orphaned_by; zit_orphaned_by_found: ("owner", true), zit_orphaned_by_missing: ("missing_xiu_symbol", false));
