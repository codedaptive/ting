// codechi:test rit
//! Explore reports graph read failures as errors, including on a miss. A source file gone after indexing is omitted
//! and listed as stale instead of failing the call.
use rusqlite::Connection;
use serde_json::json;
use ::store::location::database_path;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_calls::focused_call;

const ALPHA: &str = "export function alphaFlow() { return 1; }\n";

fn set_alpha_kind(repo: &IndexedRepo, kind: &str) {
    let connection = Connection::open(database_path(repo.root())).unwrap();
    connection
        .execute(
            "UPDATE nodes SET kind = ?1 WHERE name = 'alphaFlow'",
            [kind],
        )
        .unwrap();
}

#[test]
fn rit_a_graph_read_that_fails_is_a_tool_failure_not_an_answer() {
    let repo = IndexedRepo::new("explore-graph-read", &[("src/a.ts", ALPHA)]);
    set_alpha_kind(&repo, "invalid_kind");
    let result = focused_call(&repo, &[], json!({"query":"alphaFlow"}));
    assert!(result.is_error, "{}", result.content[0].text);
    assert!(
        result.content[0].text.contains("Tool execution failed:"),
        "{}",
        result.content[0].text
    );
}

#[test]
fn rit_a_graph_failure_during_a_miss_is_an_error_not_no_relevant_code() {
    let repo = IndexedRepo::new("explore-graph-miss", &[("src/a.ts", ALPHA)]);
    set_alpha_kind(&repo, "invalid_kind");
    let result = focused_call(&repo, &[], json!({"query":"zzzzqqqq"}));
    assert!(result.is_error, "{}", result.content[0].text);
    assert!(
        result.content[0].text.contains("Tool execution failed:"),
        "{}",
        result.content[0].text
    );
}

#[test]
fn zit_a_folder_turned_into_a_file_is_left_out_and_listed_stale() {
    let repo = IndexedRepo::new("explore-not-directory", &[("src/a.ts", ALPHA)]);
    std::fs::remove_file(repo.root().join("src/a.ts")).unwrap();
    std::fs::remove_dir(repo.root().join("src")).unwrap();
    std::fs::write(repo.root().join("src"), "replacement").unwrap();
    let result = focused_call(&repo, &[], json!({"query":"alphaFlow"}));
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(!text.contains("return 1"), "{text}");
    assert!(text.ends_with("\nStale: src/a.ts\nIndex: no revision write 1"), "{text}");
}

#[test]
fn rit_a_source_file_gone_from_disk_after_indexing_is_left_out_and_listed_stale() {
    let repo = IndexedRepo::new("explore-gone", &[("src/a.ts", ALPHA)]);
    std::fs::remove_file(repo.root().join("src/a.ts")).unwrap();
    let result = focused_call(&repo, &[], json!({"query":"alphaFlow"}));
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(!text.contains("return 1"), "{text}");
    assert!(text.ends_with("\nStale: src/a.ts\nIndex: no revision write 1"), "{text}");
}
