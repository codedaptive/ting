//! Regressions for tools-nav's pinned MCP handlers (f2b04c92 tools.ts), extending the
//! search/memory-store, callers/insert-entry, callees/insert-entry and impact/dispatch-depth1 query shapes.
//! Status calls share a lock through measurement cleanup.

use serde_json::{json, Value};
use ::server_core::anchor::RepoAnchor;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::store::location::database_path;
use ::cli_registry::tool_registry;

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

mod search;
use search::*;

mod neighbours;
use neighbours::*;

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

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        search_schema_advertises_only_the_public_scope_override,
        rit_fractional_search_limit_overfetches_before_integer_slicing,
        rit_search_obeys_each_calls_focus_and_repo_override_on_the_same_project,
        rit_search_distinguishes_outside_only_hits_from_no_hits_and_ignores_forged_focus,
        rit_callers_and_impact_keep_outside_results_while_node_and_callees_ignore_focus,
        rit_fractional_neighbour_limit_retains_the_number_in_the_notice,
    );
}
