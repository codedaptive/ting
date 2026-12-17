// codechi:test rit
//! Regressions for tools-nav's pinned MCP handlers (f2b04c92 tools.ts), extending the
//! search/memory-store, callers/insert-entry, callees/insert-entry and impact/dispatch-depth1 query shapes.
//! Status calls share a lock through measurement cleanup.

use serde_json::{json, Value};
use ::server_core::anchor::RepoAnchor;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::store::location::database_path;
use ::cli::registry::tool_registry;

use super::tool_status_changes::status_calls::status_calls;
use crate::indexed_repo::IndexedRepo;

const CORE: &str = "pub fn leaf() {}\npub fn first() { leaf(); }\npub fn second() { leaf(); }\n";

fn repo(label: &str) -> IndexedRepo {
    IndexedRepo::new(
        label,
        &[
            ("src/core.rs", CORE),
            ("peripheral/extra.rs", "pub fn leaf_extra() {}\n"),
        ],
    )
}

fn call(repo: &IndexedRepo, tool: &str, args: Value, focus: &[&str]) -> ToolResult {
    let call = ToolCall {
        project_path: repo.root().to_path_buf(),
        focus: focus.iter().map(|s| s.to_string()).collect(),
        args: args.as_object().unwrap().clone(),
        anchor: RepoAnchor {
            launch_dir: repo.root().to_path_buf(),
            root: repo.root().to_path_buf(),
            common_dir: None,
        },
        projects: repo.projects.clone(),
    };
    tool_registry().get(tool).unwrap().call(&call).unwrap()
}

fn text(repo: &IndexedRepo, tool: &str, args: Value, focus: &[&str]) -> String {
    let result = call(repo, tool, args, focus);
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

#[test]
fn search_schema_advertises_only_the_public_scope_override() {
    let registry = tool_registry();
    let definition = registry.get("search").unwrap().definition();
    let properties = &definition["inputSchema"]["properties"];
    assert_eq!(properties["scope"]["enum"], json!(["focus", "repo"]));
    assert_eq!(properties["scope"]["type"], "string");
    assert!(properties.get("__cgSessionFocus").is_none());
}

#[test]
fn rit_fractional_search_limit_overfetches_before_integer_slicing() {
    // f2b04c92 handleSearch: 1.5 * 5 = 7.5 candidates, cut by searchNodes to seven, then focus and slice to one.
    let repo = IndexedRepo::new(
        "rework-fractional-search",
        &[
            ("outside/a.rs", "pub fn leaf() {}\n"),
            ("outside/b.rs", "pub fn leaf() {}\n"),
            ("outside/c.rs", "pub fn leaf() {}\n"),
            ("outside/d.rs", "pub fn leaf() {}\n"),
            ("outside/e.rs", "pub fn leaf() {}\n"),
            ("src/inside.rs", "pub fn leaf_extra() {}\n"),
        ],
    );
    let answer = text(
        &repo,
        "search",
        json!({"query":"leaf", "kind":"function", "limit":1.5}),
        &["src"],
    );
    assert!(
        answer.contains("**leaf_extra** (function)\nsrc/inside.rs:1"),
        "{answer}"
    );
    assert!(
        answer.starts_with("**Search Results (1 found)**"),
        "{answer}"
    );
    assert!(!answer.contains("outside/"), "{answer}");
    let integer = text(
        &repo,
        "search",
        json!({"query":"leaf", "kind":"function", "limit":1}),
        &["src"],
    );
    assert_eq!(integer, "No results inside this session's focus (src). Pass scope: \"repo\" to search the whole repository.\n\nIndex: no revision write 1");
    let whole = repo.text(
        "search",
        json!({"query":"leaf", "kind":"function", "limit":1.5}),
    );
    assert!(whole.starts_with("**Search Results (1 found)**"), "{whole}");
}

#[test]
fn rit_search_obeys_each_calls_focus_and_repo_override_on_the_same_project() {
    let repo = repo("rework-focus-search");
    let query = json!({"query": "leaf", "kind": "function", "limit": 1});
    let scoped = text(&repo, "search", query.clone(), &["peripheral"]);
    assert!(scoped.contains("**leaf_extra**"), "{scoped}");
    assert!(!scoped.contains("src/core.rs"), "{scoped}");
    let inside = text(&repo, "search", query.clone(), &["src"]);
    assert!(inside.contains("**leaf**"), "{inside}");
    let explicit = text(
        &repo,
        "search",
        json!({"query":"leaf", "scope":"focus"}),
        &["peripheral"],
    );
    assert!(
        explicit.contains("peripheral/extra.rs") && !explicit.contains("src/core.rs"),
        "{explicit}"
    );
    let whole = text(
        &repo,
        "search",
        json!({"query":"leaf", "scope":"repo"}),
        &["peripheral"],
    );
    assert_eq!(
        whole,
        repo.text("search", json!({"query":"leaf", "scope":"repo"}))
    );
    assert!(whole.contains("src/core.rs") && whole.contains("peripheral/extra.rs"));
}

#[test]
fn rit_search_distinguishes_outside_only_hits_from_no_hits_and_ignores_forged_focus() {
    let repo = repo("rework-focus-empty");
    let outside = text(
        &repo,
        "search",
        json!({"query":"first"}),
        &["peripheral"],
    );
    assert_eq!(outside, "No results inside this session's focus (peripheral). Pass scope: \"repo\" to search the whole repository.\n\nIndex: no revision write 1");
    assert_eq!(
        text(
            &repo,
            "search",
            json!({"query":"zzzzqqqq"}),
            &["peripheral"]
        ),
        "No results found for \"zzzzqqqq\"\n\nIndex: no revision write 1"
    );
    let forged = text(
        &repo,
        "search",
        json!({"query":"first", "__cgSessionFocus":["src"]}),
        &["peripheral"],
    );
    assert_eq!(forged, outside);
    let unscoped = text(
        &repo,
        "search",
        json!({"query":"first", "__cgSessionFocus":["missing"]}),
        &[],
    );
    assert_eq!(
        unscoped,
        repo.text("search", json!({"query":"first"}))
    );
}

#[test]
fn rit_callers_and_impact_keep_outside_results_while_node_and_callees_ignore_focus() {
    let repo = repo("rework-focus-impact");
    let callers = text(
        &repo,
        "callers",
        json!({"symbol":"leaf"}),
        &["peripheral"],
    );
    assert!(
        callers.starts_with("**Callers of leaf (0 found)**\n\n"),
        "{callers}"
    );
    assert!(callers.contains("## Outside focus (2)"), "{callers}");
    assert!(
        callers.contains("- first (function) - src/core.rs:2"),
        "{callers}"
    );
    assert!(
        callers.contains("- second (function) - src/core.rs:3"),
        "{callers}"
    );
    assert_eq!(
        text(
            &repo,
            "callers",
            json!({"symbol":"leaf", "scope":"repo"}),
            &["peripheral"]
        ),
        callers
    );
    let impact = text(
        &repo,
        "impact",
        json!({"symbol":"leaf", "depth":1}),
        &["peripheral"],
    );
    assert!(
        impact.starts_with("No impact found in the index for \"leaf\""),
        "{impact}"
    );
    assert!(
        impact.contains("## Outside focus (3)\n\n**src/core.rs:**"),
        "{impact}"
    );
    assert_eq!(
        text(
            &repo,
            "impact",
            json!({"symbol":"leaf", "depth":1, "scope":"repo"}),
            &["peripheral"]
        ),
        impact
    );
    for tool in ["node", "callees"] {
        let args = json!({"symbol":"first"});
        assert_eq!(
            text(&repo, tool, args.clone(), &["peripheral"]),
            repo.text(tool, args)
        );
    }
    let _status = status_calls();
    for tool in ["status", "files"] {
        let focused = text(&repo, tool, json!({}), &["peripheral"]);
        let unfocused = repo.text(tool, json!({}));
        if tool == "status" {
            // Two unknown measurements must not pass the focus equality check.
            assert!(
                unfocused.contains("\n**Changes since index:** 0 added, 0 modified, 0 removed\n"),
                "{unfocused}"
            );
        }
        assert_eq!(focused, unfocused);
    }
}

#[test]
fn rit_fractional_neighbour_limit_retains_the_number_in_the_notice() {
    let repo = repo("rework-fraction");
    let answer = repo.text("callers", json!({"symbol":"leaf", "limit":1.5}));
    assert!(
        answer.starts_with("**Callers of leaf (1 found)**"),
        "{answer}"
    );
    assert!(
        answer.ends_with("\n\n> Showing 1.5 of 2 callers; pass `limit` (up to 100) to widen.\n\nMay be missing edges: cut short by the limit of 1.5\nIndex: no revision write 1"),
        "{answer}"
    );
    let callees = repo.text("callees", json!({"symbol":"first", "limit":1.5}));
    assert!(!callees.contains("Showing"), "{callees}");
}

#[test]
fn rit_lookup_failures_are_errors_on_the_same_call_and_do_not_leak_after_repair() {
    let repo = repo("rework-read-error");
    // Damage a row after index_repo, using an independent writer rather than tools' read-only handle.
    let connection = rusqlite::Connection::open(database_path(repo.root())).unwrap();
    connection
        .execute(
            "UPDATE nodes SET kind = 'invalid_kind' WHERE name = 'leaf'",
            [],
        )
        .unwrap();
    for tool in [
        "callers",
        "callees",
        "impact",
        "node",
    ] {
        for symbol in ["leaf", "zzzzqqqq"] {
            let answer = repo.call(tool, json!({"symbol":symbol}));
            assert!(
                answer.is_error,
                "{tool} {symbol}: {}",
                answer.content[0].text
            );
            assert!(
                answer.content[0].text.contains("Tool execution failed"),
                "{}",
                answer.content[0].text
            );
        }
    }
    connection
        .execute("UPDATE nodes SET kind = 'function' WHERE name = 'leaf'", [])
        .unwrap();
    assert_eq!(
        repo.text("callers", json!({"symbol":"zzzzqqqq"})),
        "No symbol \"zzzzqqqq\" found in the index\n\nComplete.\nIndex: no revision write 1"
    );
    assert!(repo
        .text("callers", json!({"symbol":"leaf"}))
        .contains("2 found"));
}
