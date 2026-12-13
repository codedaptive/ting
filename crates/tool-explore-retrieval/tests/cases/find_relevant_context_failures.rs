use super::*;

#[test]
fn malformed_live_rows_are_errors_even_when_the_query_would_miss() {
    let dir = TestProject::with_rows(
        "explore-live-error",
        &[node("leaf", NodeKind::Function, "src/a.rs", Language::Rust)],
        &[],
        &[],
        false,
    );
    let project = dir.open();
    let connection = rusqlite::Connection::open(::store::location::database_path(dir.root())).unwrap();
    connection.execute("UPDATE nodes SET kind = 'invalid_kind'", []).unwrap();
    assert!(find_relevant_context(&project, "zzmissing", &Default::default()).is_err());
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
    let project = dir.open();
    let sidecar = ::search::search::corpus::search_sidecar_path(&::store::location::database_path(dir.root()));
    std::fs::write(sidecar, b"not a SQLite database").unwrap();
    assert!(find_relevant_context(&project, "AlphaService", &Default::default()).is_err());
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
    let project = dir.open();
    let db = ::store::location::database_path(dir.root());
    let mut writer = ::search::search::corpus::SearchWriter::open(&db).unwrap();
    writer.discard(&db).unwrap();
    assert!(find_relevant_context(&project, "AlphaService", &Default::default()).is_err());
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
    let project = dir.open();
    let sidecar = ::search::search::corpus::search_sidecar_path(&::store::location::database_path(dir.root()));
    let connection = rusqlite::Connection::open(sidecar).unwrap();
    // Every reader call reads search_meta first (its generation check), so this breaks the sidecar read.
    connection.execute("DROP TABLE search_meta", []).unwrap();
    assert!(find_relevant_context(&project, "AlphaService", &Default::default()).is_err());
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
    let project = dir.open();
    let db = rusqlite::Connection::open(store::location::database_path(dir.root())).unwrap();
    db.execute("DROP TABLE edges", []).unwrap();
    assert!(find_relevant_context(&project, "PaymentService", &Default::default()).is_err());
}
