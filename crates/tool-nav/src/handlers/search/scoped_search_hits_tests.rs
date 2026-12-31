// codechi:test rit
use super::scoped_search_hits::scoped_search_hits;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::graph_project;
use ::tool_support::handlers::test_graph::symbol;

#[test]
fn rit_overfetches_before_filtering_then_cuts_before_generated_reordering() {
    let nodes = [
        symbol("best", NodeKind::Function, "leaf", "outside/best.rs", 1),
        symbol("in", NodeKind::Function, "leaf_extra", "src/a.rs", 2),
        symbol("another", NodeKind::Function, "leaf_more", "src/b.rs", 3),
    ];
    let project = graph_project("focused-search-hits", &nodes, &[]);
    let opened = project.open();
    let (hits, found) =
        scoped_search_hits(&opened, "leaf", None, 1.0, Some(&["src".into()])).unwrap();
    assert!(found);
    assert_eq!(hits.len(), 1);
    assert!(hits[0].node.file_path.starts_with("src/"));
    let (hits, found) = scoped_search_hits(&opened, "leaf", None, 1.0, Some(&[])).unwrap();
    assert!(hits.is_empty() && found);
    let (hits, found) =
        scoped_search_hits(&opened, "zzzzqqqq", None, 1.0, Some(&["src".into()])).unwrap();
    assert!(hits.is_empty() && !found);
    let (hits, _) = scoped_search_hits(&opened, "leaf", Some("not-a-kind"), 1.0, None).unwrap();
    assert!(hits.is_empty());
}

#[test]
fn rit_generated_files_are_reordered_only_after_focus_cut() {
    let nodes = [
        symbol("generated", NodeKind::Function, "leaf", "src/rpc.pb.go", 1),
        symbol("keeper", NodeKind::Function, "leaf_extra", "src/main.rs", 2),
    ];
    let project = graph_project("focused-generated-cut", &nodes, &[]);
    let (hits, _) =
        scoped_search_hits(&project.open(), "leaf", None, 1.0, Some(&["src".into()])).unwrap();
    assert_eq!(
        hits[0].node.id, "generated",
        "sorting before the cut would incorrectly promote the prefix hit"
    );
}

#[test]
fn rit_overfetch_is_fivefold_and_never_exceeds_five_hundred_candidates() {
    for (outside, limit, expected) in [(4, 1.0, 1), (5, 1.0, 0), (5, 1.5, 1), (500, 100.0, 0)] {
        let mut nodes: Vec<_> = (0..outside)
            .map(|i| {
                symbol(
                    &format!("out-{i}"),
                    NodeKind::Function,
                    "leaf",
                    &format!("outside/{i}.rs"),
                    1,
                )
            })
            .collect();
        nodes.push(symbol(
            "inside",
            NodeKind::Function,
            "leaf_extra",
            "src/a.rs",
            1,
        ));
        let project = graph_project("focused-fetch-bound", &nodes, &[]);
        let (hits, found) =
            scoped_search_hits(&project.open(), "leaf", None, limit, Some(&["src".into()]))
                .unwrap();
        assert!(found);
        assert_eq!(hits.len(), expected, "outside={outside}, limit={limit}");
    }
}
