#[path = "answers/fixture.rs"]
mod fixture;
use fixture::{fixture, rows};

#[test]
fn cycle_excludes_each_pair() {
    for link in [("b", "a"), ("c", "b"), ("c", "a")] {
        let (g, mut u) = fixture(&[("a", "b"), ("a", "c"), ("b", "c"), link]);
        u.public.insert("b".into());
        u.forwards.insert("b".into(), 3);
        let r = rows(&g, &u);
        let entries = r.as_array().unwrap();
        assert!(entries.iter().any(|row| row["evidence"]["cycle"].is_array()));
        assert!(!entries.iter().any(|row| row["kind"] == "around"));
    }
}

#[test]
fn test_copy_in_one_crate() {
    let (mut g, mut u) = fixture(&[("lib", "copy")]);
    g.nodes.get_mut("copy").unwrap().file_path = "lib/tests/copy.rs".into();
    u.folders.insert("lib/tests/copy.rs".into(), "lib".into());
    u.tests.insert("lib/tests/copy.rs".into());
    for id in ["lib", "copy"] {
        u.bodies.insert(id.into(), ("digest".into(), 25));
    }
    let r = rows(&g, &u);
    assert_eq!(r[0]["kind"], "duplicate");
    assert_eq!(r[0]["evidence"]["class"], "test/library");
    assert_eq!(r[0]["evidence"]["places"].as_array().unwrap().len(), 2);
}

#[test]
fn local_callback_blocks_move() {
    let (mut g, mut u) = fixture(&[("caller", "predicate"), ("local", "predicate")]);
    u.public.insert("predicate".into());
    u.folders.insert("local/f.py".into(), "predicate".into());
    g.edges[1].0.kind = shared_model::EdgeKind::Imports;
    assert_eq!(rows(&g, &u)[0]["kind"], "misplaced");
    u.identifiers.insert("local".into(), ["predicate".into()].into());
    assert_eq!(rows(&g, &u), serde_json::json!([]));
}
