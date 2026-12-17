// codechi:test rit
use super::explore_allocation_candidates::explore_allocation_candidates;
use super::explore_test_fixture::gather;
use super::rank::{ExploreFileGroup, RankedExplore};
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use crate::explore::diagnostics::ExploreCandidateMeta;
use crate::explore::session::ExploreLineRange;
use ::tool_support::project::test_project::node;

fn group(path: &str, nodes: Vec<Node>, meta: ExploreCandidateMeta) -> ExploreFileGroup {
    ExploreFileGroup {
        path: path.into(),
        nodes,
        meta,
    }
}

#[test]
fn a_pinned_file_is_worth_a_full_share_and_spine_comes_from_exact_nodes_or_anchors() {
    let mut g = gather();
    g.exact_ids.insert("exact".into());
    g.anchor_spans.insert(
        "src/anchored.ts".into(),
        vec![ExploreLineRange { start: 4, end: 6 }],
    );
    let exact = node(
        "exact",
        NodeKind::Function,
        "src/exact.ts",
        Language::Typescript,
    );
    let ranked = RankedExplore {
        files: vec![
            group(
                "src/pinned.ts",
                Vec::new(),
                ExploreCandidateMeta {
                    score: 9.0,
                    penalty: 0.25,
                    pinned: true,
                    named: true,
                    ..Default::default()
                },
            ),
            group(
                "src/exact.ts",
                vec![exact],
                ExploreCandidateMeta {
                    score: 7.0,
                    penalty: 0.5,
                    ..Default::default()
                },
            ),
            group(
                "src/anchored.ts",
                Vec::new(),
                ExploreCandidateMeta {
                    score: 3.0,
                    penalty: 0.75,
                    ..Default::default()
                },
            ),
            group(
                "src/plain.ts",
                Vec::new(),
                ExploreCandidateMeta {
                    score: 1.0,
                    penalty: 1.0,
                    ..Default::default()
                },
            ),
        ],
        peripheral: Vec::new(),
        grouped: 4,
        past_low_value: 4,
        past_floor: 4,
        score_floor: 1.0,
        max_graph: 1.0,
        gate_applied: false,
    };
    let candidates = explore_allocation_candidates(&ranked, &g);
    let rows: Vec<(&str, f64, f64, bool, bool, bool)> = candidates
        .iter()
        .map(|c| {
            (
                c.path.as_str(),
                c.score,
                c.worth,
                c.spine,
                c.pinned,
                c.named,
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("src/pinned.ts", 9.0, 1.0, false, true, true),
            ("src/exact.ts", 7.0, 0.5, true, false, false),
            ("src/anchored.ts", 3.0, 0.75, true, false, false),
            ("src/plain.ts", 1.0, 1.0, false, false, false),
        ]
    );
}
