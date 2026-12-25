// codechi:test zut
use super::key_moves::KeyMoves;
use super::keys_through_move::keys_through_move;
use shared::EdgeKind;
use std::collections::{BTreeSet, HashMap};
use store::EdgeKey;

fn edge(source: &str, target: &str) -> EdgeKey {
    EdgeKey {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        line: Some(12),
        col: Some(3),
    }
}

#[test]
fn hidden_keys_follow_below_and_held_keys_follow_the_layer_view() {
    for (name, keys, expected) in [
        (
            "pairs and losses sorted by old key",
            vec![edge("z", "x"), edge("z", "y"), edge("a", "y"), edge("a", "x")],
            KeyMoves {
                moved_hidden: vec![(edge("a", "x"), edge("a", "b")), (edge("z", "x"), edge("z", "b"))],
                dropped_overrides: vec![edge("a", "y"), edge("z", "y")],
                moved_held: vec![(edge("a", "x"), edge("a", "v")), (edge("z", "x"), edge("z", "v"))],
                back_to_reference: vec![edge("a", "y"), edge("z", "y")],
            },
        ),
        (
            "moved source already dropped below, held edges still follow the view",
            vec![edge("x", "x"), edge("x", "y")],
            KeyMoves {
                moved_held: vec![(edge("x", "x"), edge("x", "v"))],
                back_to_reference: vec![edge("x", "y")],
                ..KeyMoves::default()
            },
        ),
        (
            "unknown source already dropped below",
            vec![edge("unknown", "x"), edge("unknown", "y")],
            KeyMoves {
                moved_hidden: vec![],
                dropped_overrides: vec![],
                moved_held: vec![(edge("unknown", "x"), edge("unknown", "v"))],
                back_to_reference: vec![edge("unknown", "y")],
            },
        ),
        (
            "unchanged layer view",
            vec![edge("a", "same")],
            KeyMoves { dropped_overrides: vec![edge("a", "same")], ..KeyMoves::default() },
        ),
        ("unchanged below", vec![edge("a", "fixed")], KeyMoves::default()),
    ] {
        let mut held = keys.clone();
        held.extend([edge("leaving", "x"), edge("leaving", "y")]);
        let actual = keys_through_move(
            &keys,
            &held,
            &|id| (id != "unknown").then(|| format!("{id}.rs")),
            &BTreeSet::from(["x.rs".into(), "y.rs".into(), "same.rs".into()]),
            &BTreeSet::from(["x.rs".into(), "y.rs".into()]),
            &BTreeSet::from(["leaving.rs".into()]),
            &HashMap::from([("x".into(), "b".into())]),
            &HashMap::from([("x".into(), "v".into())]),
        );
        assert_eq!(actual, expected, "{name}");
    }
}
