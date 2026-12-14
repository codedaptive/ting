use super::*;

#[test]
fn grouping_excludes_changed_files_and_splits_test_only_modules() {
    let mut s = store();
    s.nodes.extend([
        node("same", "src/a.rs", "function", "L7-L8"),
        node("lib", "lib/b.rs", "function", "L1-L2"),
        node("test", "tests/b.test.ts", "function", "L1-L2"),
    ]);
    s.edges.extend([
        edge("same", "inner", false),
        edge("lib", "inner", false),
        edge("test", "inner", false),
    ]);
    let r = blast_radius(
        &store_over(&s),
        vec![with_hunk(range(4, 4, false), vec![], None, 0)],
        "HEAD",
        None,
        false,
    )
    .unwrap();
    assert_eq!(r.impacted.len(), 3);
    assert_eq!(r.modules.len(), 1);
    assert_eq!(r.modules[0].key, "lib/");
    assert_eq!(r.test_modules.len(), 1);
    assert_eq!(r.test_modules[0].key, "tests/");
}
#[test]
fn area_test_signal_tracks_test_sources_and_changed_tests() {
    let mut s = store();
    s.nodes.push(node("test", "tests/a.test.ts", "function", "L1-L2"));
    s.edges.push(Edge { kind: shared_model::EdgeKind::Contains, ..edge("test", "inner", false) });
    let f = with_hunk(range(4, 4, false), vec![], None, 0);
    s.nodes.push(node("test-file", "tests/a.test.ts", "file", "L1-L3"));
    let stale = blast_radius(&store_over(&s), vec![f.clone()], "HEAD", None, false).unwrap();
    assert_eq!(stale.areas[0].tests, AreaTests::Stale);
    assert_eq!(stale.areas[0].reached, 1);
    let updated = blast_radius(&store_over(&s), vec![f, changed("tests/a.test.ts")], "HEAD", None, false).unwrap();
    assert_eq!(updated.areas.len(), 1);
    assert_eq!(updated.areas[0].files, ["src/a.rs"]);
    assert_eq!(updated.areas[0].changed_test_files, ["tests/a.test.ts"]);
    assert_eq!(updated.areas[0].tests, AreaTests::Changed);
}
#[test]
fn area_without_tests_is_untested_and_file_seed_is_na() {
    let s = store();
    let r = blast_radius(
        &store_over(&s),
        vec![with_hunk(range(4, 4, false), vec![], None, 0)],
        "HEAD",
        None,
        false,
    )
    .unwrap();
    assert_eq!(r.areas[0].tests, AreaTests::Untested);
    assert_eq!(r.areas[0].unreached, ["inner"]);
    let r = blast_radius(&store_over(&s), vec![changed("src/a.rs")], "HEAD", None, false).unwrap();
    assert_eq!(r.areas[0].tests, AreaTests::Na);
}
#[test]
fn areas_coarsen_nested_directories_to_five() {
    let mut s = FakeStore::default();
    let mut files = vec![];
    for name in ["a", "b", "c", "d", "e", "f"] {
        let path = format!("src/{name}/file.rs");
        s.nodes.push(node(&format!("file-{name}"), &path, "file", "L1-L9"));
        files.push(changed(&path));
    }
    let r = blast_radius(&store_over(&s), files, "HEAD", None, false).unwrap();
    assert_eq!(r.areas.len(), 5);
    assert_eq!(r.areas.iter().map(|a| a.files.len()).sum::<usize>(), 6);
    assert!(r.areas.iter().any(|a| a.key == "src/" && a.files.len() == 2));
}
#[test]
fn area_hubs_rank_behaviour_before_types_then_degree() {
    let mut s = store();
    s.nodes.push(node("type", "src/a.rs", "interface", "L3-L5"));
    s.nodes.push(node("other", "src/a.rs", "function", "L3-L5"));
    for (id, degree) in [("inner", 1), ("other", 4), ("type", 99)] {
        for i in 0..degree {
            s.edges.push(Edge {
                kind: shared_model::EdgeKind::Contains,
                ..edge(&format!("missing-{i}"), id, false)
            });
        }
    }
    let r = blast_radius(
        &store_over(&s),
        vec![with_hunk(range(4, 4, false), vec![], None, 0)],
        "HEAD",
        None,
        false,
    )
    .unwrap();
    assert_eq!(r.areas[0].seed_names, ["other", "inner", "type"]);
    assert_eq!(r.areas[0].label, "other");
    assert_eq!(r.areas[0].behavioural, 2);
    assert_eq!(r.areas[0].unreached, ["inner", "other"]);
}
#[test]
fn modules_sort_by_size_then_label() {
    let mut s = store();
    s.nodes.extend([
        node("z", "z/a.rs", "function", "L1-L2"),
        node("a", "a/a.rs", "function", "L1-L2"),
        node("b", "big/a.rs", "function", "L1-L2"),
        node("c", "big/b.rs", "function", "L1-L2"),
        node("deeper", "big/a.rs", "function", "L3-L4"),
    ]);
    s.edges.extend([
        edge("z", "inner", false),
        edge("a", "inner", false),
        edge("b", "inner", false),
        edge("c", "inner", false),
        edge("deeper", "b", false),
    ]);
    let r = blast_radius(
        &store_over(&s),
        vec![with_hunk(range(4, 4, false), vec![], None, 0)],
        "HEAD",
        None,
        false,
    )
    .unwrap();
    let big = &r.modules[0];
    assert_eq!(big.files, ["big/a.rs", "big/b.rs"]);
    assert_eq!(big.from, ["src/a.rs"]);
    let names: Vec<_> = big.symbols.iter().map(|h| h.node.id.as_str()).collect();
    assert_eq!(names, ["b", "c", "deeper"]);
    assert_eq!(
        r.modules.iter().map(|m| m.label.as_str()).collect::<Vec<_>>(),
        ["b", "a", "z"]
    );
}
