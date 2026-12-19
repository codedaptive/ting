// codechi:test zut
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use super::base_move_plan::BaseMovePlan;
use super::plan_base_move::plan_base_move;
use ::shared::{FileRecord, Language};

fn set(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|p| p.to_string()).collect()
}

#[test]
fn plan_base_move_rereads_only_changed_paths_and_returns_base_equal_ones() {
    let layer: BTreeMap<&str, Option<&str>> = BTreeMap::from([
        ("a.rs", Some("a1")),
        ("b.rs", Some("b1")),
        ("c.rs", Some("c1")),
        ("d.rs", Some("d1")),
        ("n.rs", None),
        ("x.rs", Some("x1")),
        ("y.rs", Some("y1")),
    ]);
    let base: BTreeMap<&str, Option<&str>> = BTreeMap::from([
        ("a.rs", Some("a0")),
        ("b.rs", Some("b0")),
        ("c.rs", Some("c0")),
        ("d.rs", Some("d1")),
        ("n.rs", None),
        ("x.rs", Some("x1")),
        ("y.rs", Some("y1")),
    ]);
    let disk: BTreeMap<&str, Option<&str>> = BTreeMap::from([
        ("a.rs", Some("a1")),
        ("b.rs", Some("b2")),
        ("c.rs", Some("c0")),
        ("d.rs", Some("d1")),
        ("n.rs", Some("n1")),
        ("x.rs", Some("x0")),
        ("y.rs", Some("y1")),
    ]);
    let held = set(&["a.rs", "b.rs", "c.rs", "d.rs", "k.rs"]);
    let own = set(&["a.rs", "b.rs", "c.rs", "n.rs"]);
    let expected = BaseMovePlan {
        base_changed: set(&["d.rs", "x.rs", "y.rs"]),
        reread: vec!["b.rs".into(), "n.rs".into(), "x.rs".into()],
        returning: vec!["c.rs".into(), "d.rs".into()],
    };
    for (case, recorded_base, recorded_head, asked_from) in [
        ("recorded base revision", Some("b0"), Some("h0"), "b0"),
        ("no recorded base revision falls back to head", None, Some("h0"), "h0"),
    ] {
        let asked = RefCell::new(Vec::new());
        let plan = plan_base_move(
            &own,
            &held,
            recorded_base.map(String::from),
            recorded_head.map(String::from),
            &mut |from| {
                asked.borrow_mut().push(from.map(String::from));
                Ok(set(&["d.rs", "x.rs", "y.rs"]))
            },
            &mut |p| {
                Ok(layer[p].map(|hash| FileRecord {
                    path: p.into(),
                    content_hash: hash.into(),
                    language: Language::Rust,
                    size: 1,
                    modified_at: 2,
                    indexed_at: 3,
                    node_count: 1,
                    errors: None,
                    test_level: None,
                    generated: None,
                    reads_env: None,
                }))
            },
            &mut |p| Ok(base[p].map(String::from)),
            &|p, hash, _| disk[p] == Some(hash),
            &|p| disk[p].map(String::from),
        )
        .unwrap();
        assert_eq!(*asked.borrow(), vec![Some(asked_from.to_string())], "{case}");
        assert_eq!(plan, expected, "{case}");
    }
}
