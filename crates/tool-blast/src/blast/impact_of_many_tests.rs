// codechi:test rit
use super::impact_of_many::impact_of_many;
use super::IncomingEdge;
use crate::test_support::{node, FakeStore};

fn edge(source: &str, target: &str, kind: &str, questionable: bool) -> IncomingEdge {
    IncomingEdge {
        source: source.into(),
        target: target.into(),
        kind: kind.into(),
        questionable,
    }
}
fn store() -> FakeStore {
    FakeStore {
        nodes: ["seed", "a", "b", "m", "z"]
            .iter()
            .map(|id| node(id, "x.rs", "function", "L1-L2"))
            .collect(),
        edges: vec![
            edge("a", "seed", "calls", true),
            edge("b", "a", "calls", false),
        ],
        ..Default::default()
    }
}
fn ids(walk: &[super::walk_hit::WalkHit]) -> Vec<(String, String, u32, bool)> {
    walk.iter()
        .map(|h| (h.id.clone(), h.relation.clone(), h.depth, h.node.is_some()))
        .collect()
}

#[test]
fn lockstep_walks_differ_only_on_questionable_edges() {
    let s = store();
    let seed = vec![node("seed", "x.rs", "function", "L1-L2")];
    let walks = impact_of_many(&s, &seed, None, &[false, true]).unwrap();
    assert_eq!(walks.len(), 2);
    assert_eq!(
        ids(&walks[0]),
        [
            ("a".into(), "calls".into(), 1, true),
            ("b".into(), "calls".into(), 2, true)
        ]
    );
    assert!(walks[1].is_empty());
}

#[test]
fn the_depth_limit_stops_the_walk() {
    let s = store();
    let seed = vec![node("seed", "x.rs", "function", "L1-L2")];
    let walks = impact_of_many(&s, &seed, Some(1), &[false]).unwrap();
    assert_eq!(ids(&walks[0]), [("a".into(), "calls".into(), 1, true)]);
}

#[test]
fn edges_into_one_node_come_in_kind_then_source_order() {
    let mut s = store();
    s.edges = vec![
        edge("m", "seed", "references", false),
        edge("z", "seed", "calls", false),
        edge("b", "seed", "calls", false),
    ];
    let seed = vec![node("seed", "x.rs", "function", "L1-L2")];
    let walks = impact_of_many(&s, &seed, None, &[false]).unwrap();
    let order: Vec<&str> = walks[0].iter().map(|h| h.id.as_str()).collect();
    assert_eq!(order, ["b", "z", "m"]);
}

#[test]
fn a_dangling_source_is_a_hit_without_a_node() {
    let mut s = store();
    s.edges = vec![edge("ghost", "seed", "calls", false)];
    let seed = vec![node("seed", "x.rs", "function", "L1-L2")];
    let walks = impact_of_many(&s, &seed, None, &[false]).unwrap();
    assert_eq!(ids(&walks[0]), [("ghost".into(), "calls".into(), 1, false)]);
}
