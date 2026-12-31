// codechi:test zit
use super::super::rendering::explore_render_fixture_tests::edge;
use super::*;
use ::shared::EdgeKind;
#[test]
fn restart_mass_is_conserved_and_disconnected_nodes_get_no_seeded_mass() {
    let scores = compute_graph_relevance(
        &["a".into(), "b".into(), "c".into()],
        &[edge("a", "b", EdgeKind::Calls)],
        &std::collections::HashSet::from(["a".into()]),
    );
    assert!((scores.values().sum::<f64>() - 1.0).abs() < 1e-12);
    assert!(scores["a"] > scores["b"]);
    assert_eq!(scores["c"], 0.0);
}
