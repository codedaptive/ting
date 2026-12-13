use shared::{Language, NodeKind};
use tool_explore_retrieval::*;
use tool_support_project::test_project::{node, TestProject};
#[test]
fn retrieval_uses_real_store_exact_prefix_and_camel_infix_channels() {
    let nodes = [
        node("PaymentService", NodeKind::Class, "src/payment.rs", Language::Rust),
        node("getProfileInfoV2", NodeKind::Method, "src/profile.rs", Language::Rust),
        node("CallbackOps", NodeKind::Union, "src/callback.rs", Language::Rust),
    ];
    let dir = TestProject::with_rows("explore-retrieval", &nodes, &[], &[], false);
    let project = dir.open();
    for query in ["PaymentService", "profileInfo", "CallbackOps"] {
        let found = find_relevant_context(&project, query, &Default::default()).unwrap();
        assert!(!found.subgraph.is_empty(), "{query}");
    }
    assert!(find_relevant_context(&project, "", &Default::default()).unwrap().subgraph.is_empty());
    assert!(find_relevant_context(&project, "xyz_nonexistent_zzq", &Default::default())
        .unwrap()
        .subgraph
        .is_empty());
    let found = find_relevant_context(
        &project,
        "PaymentService CallbackOps",
        &FindRelevantContextOptions { max_nodes: 1, ..Default::default() },
    )
    .unwrap();
    assert!(found.subgraph.len() <= 1);
}

#[test]
fn a_zero_search_limit_or_a_zero_node_budget_asks_nothing_and_is_not_a_failure() {
    let nodes = [node("PaymentService", NodeKind::Class, "src/payment.rs", Language::Rust)];
    let dir = TestProject::with_rows("explore-zero-budget", &nodes, &[], &[], false);
    let project = dir.open();
    let no_search = FindRelevantContextOptions { search_limit: 0, ..Default::default() };
    let no_nodes = FindRelevantContextOptions { max_nodes: 0, ..Default::default() };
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
        ("missing", FindRelevantContextOptions { search_limit: 0, ..Default::default() }),
        ("missing", FindRelevantContextOptions { max_nodes: 0, ..Default::default() }),
        ("missing", FindRelevantContextOptions::default()),
    ] {
        project.graph().record_error(::store::StoreError::Unreadable {
            path: ::store::location::database_path(dir.root()),
            reason: "context read failed".into(),
        });
        let reason = find_relevant_context(&project, query, &opts).unwrap_err();
        assert!(reason.contains("context read failed"), "{reason}");
        assert!(project.graph().take_error().is_none());
    }
}

#[path = "find_relevant_context_failures.rs"]
mod failures;
