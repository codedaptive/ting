// codechi:test rit
use super::super::gather::ExploreGather;
use super::super::rendering::explore_render_fixture_tests::gather;
use super::rescue_explore_signature_types::rescue_explore_signature_types;
use super::ExploreFileGroup;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use crate::explore::diagnostics::ExploreCandidateMeta;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;
use std::collections::{HashMap, HashSet};

/// Each `(seed, type, type path)` is a function seed with a references edge to its type. The seeds form the tier in
/// the order given, and their nodes are in the subgraph.
fn project_with(pairs: &[(&str, &str, &str)]) -> (TestProject, ExploreGather) {
    let mut nodes: Vec<Node> = Vec::new();
    let mut edges = Vec::new();
    let mut g = gather();
    for &(seed, ty, ty_path) in pairs {
        let seed_node = node(
            seed,
            NodeKind::Function,
            &format!("src/{seed}.ts"),
            Language::Typescript,
        );
        g.subgraph.insert(seed_node.clone());
        nodes.push(seed_node);
        if !nodes.iter().any(|n| n.id == ty) {
            nodes.push(node(ty, NodeKind::Interface, ty_path, Language::Typescript));
        }
        edges.push(Edge {
            source: seed.into(),
            target: ty.into(),
            kind: EdgeKind::References,
            metadata: None,
            line: None,
            column: None,
            provenance: None,
        });
        g.tier_order.push(seed.into());
        g.tier_ids.insert(seed.into());
    }
    let fixture = TestProject::with_rows("rescue-signature", &nodes, &edges, &[], false);
    (fixture, g)
}

fn paths(groups: &[ExploreFileGroup]) -> Vec<&str> {
    groups.iter().map(|f| f.path.as_str()).collect()
}

#[test]
fn rit_a_type_with_no_graph_mass_is_admitted_and_its_file_joins_the_named_set() {
    let (fixture, mut g) = project_with(&[("s1", "t1", "src/t1.ts")]);
    let project = fixture.open();
    let mut relevant = Vec::new();
    let mut named = HashSet::new();
    let rescued = rescue_explore_signature_types(
        &project,
        &mut g,
        &mut relevant,
        &[],
        &HashMap::new(),
        1.0,
        &mut named,
        None,
    );
    assert_eq!(rescued, HashSet::from(["src/t1.ts".to_string()]));
    assert_eq!(paths(&relevant), ["src/t1.ts"]);
    assert_eq!(relevant[0].meta.score, 45.0);
    assert!(named.contains("src/t1.ts"));
    assert!(g.subgraph.contains("t1"));
}

#[test]
fn rit_rescued_files_join_in_first_admission_order_and_a_type_is_admitted_once() {
    let (fixture, mut g) = project_with(&[
        ("s1", "t1", "src/t1.ts"),
        ("s2", "t2", "src/t2.ts"),
        ("s3", "t1", "src/t1.ts"),
    ]);
    let project = fixture.open();
    let mut relevant = Vec::new();
    let mut named = HashSet::new();
    rescue_explore_signature_types(
        &project,
        &mut g,
        &mut relevant,
        &[],
        &HashMap::new(),
        1.0,
        &mut named,
        None,
    );
    assert_eq!(paths(&relevant), ["src/t1.ts", "src/t2.ts"]);
}

#[test]
fn rit_a_type_whose_file_has_graph_mass_at_six_percent_of_the_maximum_is_left_alone() {
    let (fixture, mut g) = project_with(&[("s1", "t1", "src/t1.ts")]);
    let project = fixture.open();
    let mut relevant = Vec::new();
    let mut named = HashSet::new();
    let masses = HashMap::from([("src/t1.ts".to_string(), 0.06)]);
    let rescued = rescue_explore_signature_types(
        &project,
        &mut g,
        &mut relevant,
        &[],
        &masses,
        1.0,
        &mut named,
        None,
    );
    assert!(rescued.is_empty());
    assert!(relevant.is_empty());
}

#[test]
fn rit_a_type_file_already_matching_two_terms_is_left_alone() {
    let (fixture, mut g) = project_with(&[("s1", "t1", "src/t1.ts")]);
    let project = fixture.open();
    let mut relevant = vec![ExploreFileGroup {
        path: "src/t1.ts".into(),
        nodes: Vec::new(),
        meta: ExploreCandidateMeta {
            term_hits: 2,
            ..Default::default()
        },
    }];
    let mut named = HashSet::new();
    let rescued = rescue_explore_signature_types(
        &project,
        &mut g,
        &mut relevant,
        &[],
        &HashMap::new(),
        1.0,
        &mut named,
        None,
    );
    assert!(rescued.is_empty());
    assert_eq!(relevant.len(), 1);
}

#[test]
fn rit_a_type_outside_the_focus_is_not_rescued() {
    let (fixture, mut g) = project_with(&[("s1", "t1", "src/t1.ts")]);
    let project = fixture.open();
    let mut relevant = Vec::new();
    let mut named = HashSet::new();
    let focus = vec!["src/s1.ts".to_string()];
    let rescued = rescue_explore_signature_types(
        &project,
        &mut g,
        &mut relevant,
        &[],
        &HashMap::new(),
        1.0,
        &mut named,
        Some(focus.as_slice()),
    );
    assert!(rescued.is_empty());
    assert!(relevant.is_empty());
}
