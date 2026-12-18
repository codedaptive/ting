// codechi:test rit
use super::seeded_build_answer::seeded_build_answer;
use super::BuildAnswer;
use ::store::GraphCounts;

#[test]
fn seed_reports_the_caught_up_graph_and_no_build_work() {
    let counts = GraphCounts { files: 3, nodes: 17, edges: 11, pending_references: 8 };
    assert_eq!(
        seeded_build_answer(&counts, 42.5),
        BuildAnswer {
            success: true,
            cancelled: false,
            files_discovered: 3,
            files_indexed: 3,
            files_unsupported: 0,
            files_skipped: 0,
            files_errored: 0,
            nodes_created: 17,
            edges_created: 11,
            references_stored: 0,
            errors: vec![],
            resolution_error: None,
            total_ms: 42.5,
            warnings: vec![],
        }
    );
}
