use super::*;

#[test]
fn dirty_hash_keeps_raw_paths_and_vcs_order() {
    let root = Path::new("/project");
    let nested = root.join("c.rs");
    let vcs = project();
    vcs.make_repository(&nested).unwrap();
    let pin = vcs.commit_index(&nested, "a", "a@b", "first").unwrap();
    vcs.record_nested_repository(root, "c.rs", &pin).unwrap();
    vcs.apply(root, Step::Write("b.rs", "remove")).unwrap();
    vcs.stage_all(root).unwrap();
    vcs.commit_index(root, "a", "a@b", "pin").unwrap();
    vcs.commit_index(&nested, "a", "a@b", "advance").unwrap();
    vcs.apply(root, Step::Remove("b.rs")).unwrap();
    vcs.apply(root, Step::Write("a.rs", "a")).unwrap();
    for (steps, expected) in [
        (vec![], "49171f9cf25e4fc391005079851d8621a784d02c7d227bfc6cdd37286935784a"),
        (vec![Step::WriteRaw(b"\xff.rs", "a")], "dc425b6855ea77cf4eb662c5fc71179c67842368212e19e978748c950549a5f4"),
        (vec![Step::Write("～", "a"), Step::Write("😀", "b")], "d845557a03967987d6f2cdff054f75bd9ffbec4e5e4c0d71a092f0fbf4d803b2"),
    ] {
        let fresh = project();
        let client = if steps.is_empty() { &vcs } else { &fresh };
        for step in steps { client.apply(root, step).unwrap(); }
        let checkpoint = read_checkpoint(root, client, || Some(0));
        assert_eq!(checkpoint.dirty, Dirty::Hash(expected.into()));
    }
}
