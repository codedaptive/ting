use shared_model::{Language, NodeKind};
use tool_explore_retrieval::*;
use graph_reader::contracts::rows::node;
use project_fake::FakeProject;
use tool_protocol::ProjectHandle;
#[test]
fn retrieval_uses_exact_prefix_and_camel_infix_channels() {
    let nodes = [
        node("PaymentService", NodeKind::Class, "PaymentService", "PaymentService", "src/payment.rs", Language::Rust, 1),
        node("getProfileInfoV2", NodeKind::Method, "getProfileInfoV2", "getProfileInfoV2", "src/profile.rs", Language::Rust, 1),
        node("CallbackOps", NodeKind::Union, "CallbackOps", "CallbackOps", "src/callback.rs", Language::Rust, 1),
    ];
    let project = FakeProject::with_rows("/fixture", &graph_api::StoreBatch {
        nodes: &nodes, ..Default::default()
    }).unwrap();
    for (query, id) in [
        ("PaymentService", "PaymentService"),
        ("payment", "PaymentService"),
        ("profileInfo", "getProfileInfoV2"),
        ("CallbackOps", "CallbackOps"),
    ] {
        let found = find_relevant_context(&project, query, &Default::default()).unwrap();
        assert!(found.subgraph.contains(id), "{query}");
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
    let nodes = [node("PaymentService", NodeKind::Class, "PaymentService", "PaymentService", "src/payment.rs", Language::Rust, 1)];
    let project = FakeProject::with_rows("/fixture", &graph_api::StoreBatch {
        nodes: &nodes, ..Default::default()
    }).unwrap();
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
    let project = FakeProject::new("/fixture");
    for (query, opts) in [
        ("", FindRelevantContextOptions::default()),
        ("missing", FindRelevantContextOptions { search_limit: 0, ..Default::default() }),
        ("missing", FindRelevantContextOptions { max_nodes: 0, ..Default::default() }),
        ("missing", FindRelevantContextOptions::default()),
    ] {
        project.record_error(graph_api::GraphError::Unreadable("context read failed".into()));
        let reason = find_relevant_context(&project, query, &opts).unwrap_err();
        assert!(reason.contains("context read failed"), "{reason}");
        assert!(project.take_error().is_none());
    }
}

#[test]
fn search_failure_reaches_the_caller() {
    let nodes = [node("payment", NodeKind::Class, "PaymentService", "PaymentService", "src/pay.rs", Language::Rust, 1)];
    let rows = graph_api::StoreBatch { nodes: &nodes, ..Default::default() };
    let mut project = FakeProject::with_rows("/fixture", &rows).unwrap();
    project.search_mut().fail_context_search("context sidecar unavailable");
    let error = find_relevant_context(&project, "PaymentService", &Default::default()).unwrap_err();
    assert_eq!(error, "context sidecar unavailable");
}
