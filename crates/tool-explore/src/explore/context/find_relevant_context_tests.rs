// codechi:test rit
use super::*;
use ::shared::Language;
use ::shared::NodeKind;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_retrieval_uses_real_store_exact_prefix_and_camel_infix_channels() {
    let nodes = [
        node(
            "PaymentService",
            NodeKind::Class,
            "src/payment.rs",
            Language::Rust,
        ),
        node(
            "getProfileInfoV2",
            NodeKind::Method,
            "src/profile.rs",
            Language::Rust,
        ),
        node(
            "CallbackOps",
            NodeKind::Union,
            "src/callback.rs",
            Language::Rust,
        ),
    ];
    let dir = TestProject::with_rows("explore-retrieval", &nodes, &[], &[], false);
    let project = dir.open();
    for query in ["PaymentService", "profileInfo", "CallbackOps"] {
        let found = find_relevant_context(&project, query, &Default::default()).unwrap();
        assert!(!found.subgraph.is_empty(), "{query}");
    }
    assert!(find_relevant_context(&project, "", &Default::default())
        .unwrap()
        .subgraph
        .is_empty());
    assert!(
        find_relevant_context(&project, "xyz_nonexistent_zzq", &Default::default())
            .unwrap()
            .subgraph
            .is_empty()
    );
    let found = find_relevant_context(
        &project,
        "PaymentService CallbackOps",
        &FindRelevantContextOptions {
            max_nodes: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(found.subgraph.len() <= 1);
}

#[test]
fn a_zero_search_limit_or_a_zero_node_budget_asks_nothing_and_is_not_a_failure() {
    let nodes = [node(
        "PaymentService",
        NodeKind::Class,
        "src/payment.rs",
        Language::Rust,
    )];
    let dir = TestProject::with_rows("explore-zero-budget", &nodes, &[], &[], false);
    let project = dir.open();
    let no_search = FindRelevantContextOptions {
        search_limit: 0,
        ..Default::default()
    };
    let no_nodes = FindRelevantContextOptions {
        max_nodes: 0,
        ..Default::default()
    };
    for opts in [no_search, no_nodes] {
        let found = find_relevant_context(&project, "PaymentService", &opts).unwrap();
        assert!(found.subgraph.is_empty());
        assert!(!found.low_confidence);
    }
}

#[test]
fn a_pending_graph_failure_is_reported_before_empty_or_zero_budget_success() {
    let dir = TestProject::with_rows("explore-pending-error", &[], &[], &[], false);
    let project = dir.open();
    for (query, opts) in [
        ("", FindRelevantContextOptions::default()),
        (
            "missing",
            FindRelevantContextOptions {
                search_limit: 0,
                ..Default::default()
            },
        ),
        (
            "missing",
            FindRelevantContextOptions {
                max_nodes: 0,
                ..Default::default()
            },
        ),
        ("missing", FindRelevantContextOptions::default()),
    ] {
        project
            .graph()
            .record_error(::store::StoreError::Unreadable {
                path: ::store::location::database_path(dir.root()),
                reason: "context read failed".into(),
            });
        let reason = find_relevant_context(&project, query, &opts).unwrap_err();
        assert!(reason.contains("context read failed"), "{reason}");
        assert!(project.graph().take_error().is_none());
    }
}

#[test]
fn rit_malformed_live_rows_are_errors_even_when_the_query_would_miss() {
    let dir = TestProject::with_rows(
        "explore-live-error",
        &[node("leaf", NodeKind::Function, "src/a.rs", Language::Rust)],
        &[],
        &[],
        false,
    );
    let project = dir.open();
    let connection =
        rusqlite::Connection::open(::store::location::database_path(dir.root())).unwrap();
    connection
        .execute("UPDATE nodes SET kind = 'invalid_kind'", [])
        .unwrap();
    assert!(find_relevant_context(&project, "zzmissing", &Default::default()).is_err());
}

#[test]
fn rit_an_unreadable_sidecar_is_an_error_not_a_successful_context_fallback() {
    let dir = TestProject::with_rows(
        "context-sidecar-open-error",
        &[node(
            "AlphaService",
            NodeKind::Class,
            "src/a.rs",
            Language::Rust,
        )],
        &[],
        &[],
        false,
    );
    let project = dir.open();
    let sidecar = ::search::search::corpus::search_sidecar_path(
        &::store::location::database_path(dir.root()),
    );
    std::fs::write(sidecar, b"not a SQLite database").unwrap();
    assert!(find_relevant_context(&project, "AlphaService", &Default::default()).is_err());
}

#[test]
fn rit_a_discarded_reader_is_an_error_not_a_successful_context_fallback() {
    let dir = TestProject::with_rows(
        "context-sidecar-refresh-error",
        &[node(
            "AlphaService",
            NodeKind::Class,
            "src/a.rs",
            Language::Rust,
        )],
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
fn rit_a_sidecar_read_failure_is_an_error_even_if_like_can_find_the_symbol() {
    let dir = TestProject::with_rows(
        "context-sidecar-read-error",
        &[node(
            "AlphaService",
            NodeKind::Class,
            "src/a.rs",
            Language::Rust,
        )],
        &[],
        &[],
        true,
    );
    let project = dir.open();
    let sidecar = ::search::search::corpus::search_sidecar_path(
        &::store::location::database_path(dir.root()),
    );
    let connection = rusqlite::Connection::open(sidecar).unwrap();
    // Every reader call reads search_meta first (its generation check), so this breaks the sidecar read.
    connection.execute("DROP TABLE search_meta", []).unwrap();
    assert!(find_relevant_context(&project, "AlphaService", &Default::default()).is_err());
}
