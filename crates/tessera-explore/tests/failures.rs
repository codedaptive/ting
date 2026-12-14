//! Failed live reads must reach the MCP caller, even when another channel has a hit.
use shared_model::{Language, NodeKind};
use tool_support_project::test_project::{node, TestProject};
use tool_support_registry::index_root_fixture_tests::{open_table, wire_call};

fn request(dir: &TestProject, query: &str) -> tool_protocol::ToolCall {
    use tool_protocol::Projects;
    let projects = open_table();
    projects.open(dir.root()).unwrap();
    wire_call(dir.root(), dir.root(), serde_json::json!({"query": query}), &projects)
}

fn failure(request: tool_protocol::ToolCall) -> String {
    let registry = cli_registry::tool_registry();
    let answer = registry.get("explore").unwrap().call(&request).unwrap();
    assert!(answer.is_error, "{}", answer.content[0].text);
    assert!(answer.content[0].text.contains("Tool execution failed:"), "{}", answer.content[0].text);
    answer.content[0].text.clone()
}

#[test]
fn malformed_live_rows_are_errors_even_when_the_query_would_miss() {
    let dir = TestProject::with_rows(
        "explore-live-error",
        &[node("leaf", NodeKind::Function, "src/a.rs", Language::Rust)],
        &[],
        &[],
        false,
    );
    let call = request(&dir, "zzmissing");
    let connection = rusqlite::Connection::open(::store::location::database_path(dir.root())).unwrap();
    connection.execute("UPDATE nodes SET kind = 'invalid_kind'", []).unwrap();
    failure(call);
}

#[test]
fn an_unreadable_sidecar_is_an_error_not_a_successful_context_fallback() {
    let dir = TestProject::with_rows(
        "context-sidecar-open-error",
        &[node("AlphaService", NodeKind::Class, "src/a.rs", Language::Rust)],
        &[],
        &[],
        false,
    );
    let call = request(&dir, "AlphaService");
    let sidecar = search_sidecar::search_sidecar_path(&::store::location::database_path(dir.root()));
    std::fs::write(sidecar, b"not a SQLite database").unwrap();
    failure(call);
}

#[test]
fn a_discarded_reader_is_an_error_not_a_successful_context_fallback() {
    let dir = TestProject::with_rows(
        "context-sidecar-refresh-error",
        &[node("AlphaService", NodeKind::Class, "src/a.rs", Language::Rust)],
        &[],
        &[],
        true,
    );
    let call = request(&dir, "AlphaService");
    let db = ::store::location::database_path(dir.root());
    let mut writer = search_writer::SearchWriter::open(&db).unwrap();
    writer.discard(&db).unwrap();
    failure(call);
}

#[test]
fn a_sidecar_read_failure_is_an_error_even_if_like_can_find_the_symbol() {
    let dir = TestProject::with_rows(
        "context-sidecar-read-error",
        &[node("AlphaService", NodeKind::Class, "src/a.rs", Language::Rust)],
        &[],
        &[],
        true,
    );
    let call = request(&dir, "AlphaService");
    let sidecar = search_sidecar::search_sidecar_path(&::store::location::database_path(dir.root()));
    let connection = rusqlite::Connection::open(sidecar).unwrap();
    // Every reader call reads search_meta first (its generation check), so this breaks the sidecar read.
    connection.execute("DROP TABLE search_meta", []).unwrap();
    failure(call);
}

#[test]
fn a_failed_dominant_file_read_does_not_return_unranked_matches() {
    let dir = TestProject::with_rows(
        "dominance",
        &[node("PaymentService", NodeKind::Class, "a.rs", Language::Rust)],
        &[],
        &[],
        false,
    );
    let call = request(&dir, "PaymentService");
    let db = rusqlite::Connection::open(store::location::database_path(dir.root())).unwrap();
    db.execute("DROP TABLE edges", []).unwrap();
    failure(call);
}

#[test]
fn dominant_file_read_errors_reach_the_caller() {
    let fixture = TestProject::new("dominant-error", &[], false);
    let call = request(&fixture, "core");
    let db = rusqlite::Connection::open(store::location::database_path(fixture.root())).unwrap();
    db.execute("DROP TABLE edges", []).unwrap();
    failure(call);
}

#[cfg(unix)]
#[test]
fn symlink_loops_are_not_reported_as_missing_files() {
    // A nonempty index and an unresolved, extensionless path trigger the disk probe.
    let fixture = TestProject::new("path-error", &[("src/good.rs", Language::Rust, 1)], false);
    let call = request(&fixture, "explain src/loop");
    std::fs::create_dir(fixture.root().join("src")).unwrap();
    std::os::unix::fs::symlink("loop", fixture.root().join("src/loop")).unwrap();
    let message = failure(call);
    assert!(message.contains("checking source `src/loop`"), "{message}");
}
