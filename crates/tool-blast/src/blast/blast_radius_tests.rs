// codechi:test rit
use super::{blast_radius, AreaTests, IncomingEdge};
use crate::test_support::{changed, node, FakeStore};
use tool_support::queries_shared::{
    ChangeStatus, ChangedFile, Hunk, HunkLine, HunkShape, LineRange,
};

fn store() -> FakeStore {
    FakeStore {
        nodes: vec![
            node("file", "src/a.rs", "file", "L1-L9"),
            node("outer", "src/a.rs", "class", "L1-L9"),
            node("inner", "src/a.rs", "method", "L3-L5"),
        ],
        ..Default::default()
    }
}
fn range(start: u32, end: u32, deletion: bool) -> LineRange {
    LineRange {
        start,
        end,
        deletion,
    }
}
fn with_hunk(
    r: LineRange,
    lines: Vec<HunkLine>,
    shape: Option<HunkShape>,
    dropped: u32,
) -> ChangedFile {
    let mut f = changed("src/a.rs");
    f.ranges.push(r);
    f.hunks.push(Hunk {
        range: r,
        lines,
        shape,
        dropped,
    });
    f
}
fn line(n: Option<u32>, sign: char, text: &str) -> HunkLine {
    HunkLine {
        n,
        sign,
        text: text.into(),
    }
}
fn seeds(s: &FakeStore, f: ChangedFile) -> Vec<String> {
    blast_radius(s, vec![f], "HEAD", Some(1), false)
        .unwrap()
        .seeds
        .iter()
        .map(|s| s.node.id.clone())
        .collect()
}
fn edge(source: &str, target: &str, questionable: bool) -> IncomingEdge {
    IncomingEdge {
        source: source.into(),
        target: target.into(),
        kind: "calls".into(),
        questionable,
    }
}
#[test]
fn innermost_symbol_alone_owns_a_nested_line() {
    assert_eq!(
        seeds(&store(), with_hunk(range(4, 4, false), vec![], None, 0)),
        ["inner"]
    );
}
#[test]
fn equal_innermost_spans_are_both_kept() {
    let mut s = store();
    s.nodes.push(node("twin", "src/a.rs", "method", "L3-L5"));
    assert_eq!(
        seeds(&s, with_hunk(range(4, 4, false), vec![], None, 0)),
        ["inner", "twin"]
    );
}
#[test]
fn comment_outside_every_symbol_seeds_the_file() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == "file" || n.id == "inner");
    assert_eq!(
        seeds(
            &s,
            with_hunk(
                range(2, 2, false),
                vec![line(Some(2), '+', "// comment")],
                None,
                0
            )
        ),
        ["file"]
    );
}
#[test]
fn added_blank_separator_is_set_aside_when_nothing_removed() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == "file" || n.id == "inner");
    assert_eq!(
        seeds(
            &s,
            with_hunk(
                range(2, 3, false),
                vec![line(Some(2), '+', " "), line(Some(3), '+', "fn x")],
                None,
                0
            )
        ),
        ["inner"]
    );
}
#[test]
fn blank_separator_counts_when_hunk_removed_something() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == "file" || n.id == "inner");
    assert_eq!(
        seeds(
            &s,
            with_hunk(
                range(2, 3, false),
                vec![
                    line(None, '-', "old"),
                    line(Some(2), '+', " "),
                    line(Some(3), '+', "fn x")
                ],
                None,
                0
            )
        ),
        ["inner", "file"]
    );
}
#[test]
fn all_aside_lines_count_instead_of_disappearing() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == "file" || n.id == "inner");
    assert_eq!(
        seeds(
            &s,
            with_hunk(range(2, 2, false), vec![line(Some(2), '+', " ")], None, 0)
        ),
        ["file"]
    );
}
#[test]
fn counted_shape_sets_aside_dropped_blank_lines() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == "file" || n.id == "inner");
    let shape = HunkShape {
        removed: 0,
        blank_added: vec![2],
        removed_all_blank: false,
    };
    assert_eq!(
        seeds(&s, with_hunk(range(2, 3, false), vec![], Some(shape), 2)),
        ["inner"]
    );
}
#[test]
fn deletion_belongs_to_symbol_spanning_both_sides() {
    assert_eq!(
        seeds(
            &store(),
            with_hunk(range(4, 4, true), vec![line(None, '-', "code")], None, 0)
        ),
        ["inner"]
    );
}
#[test]
fn ownerless_nonblank_deletion_seeds_file() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == "file" || n.id == "inner");
    assert_eq!(
        seeds(
            &s,
            with_hunk(range(5, 5, true), vec![line(None, '-', "code")], None, 0)
        ),
        ["file"]
    );
}
#[test]
fn ownerless_all_blank_deletion_seeds_nothing() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == "file" || n.id == "inner");
    assert!(seeds(
        &s,
        with_hunk(range(5, 5, true), vec![line(None, '-', " ")], None, 0)
    )
    .is_empty());
}
#[test]
fn counted_blank_deletion_includes_dropped_lines() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == "file" || n.id == "inner");
    let shape = HunkShape {
        removed: 2,
        blank_added: vec![],
        removed_all_blank: true,
    };
    assert!(seeds(&s, with_hunk(range(5, 5, true), vec![], Some(shape), 2)).is_empty());
}
#[test]
fn hand_built_blank_deletion_with_dropped_lines_seeds_file() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == "file" || n.id == "inner");
    assert_eq!(
        seeds(
            &s,
            with_hunk(range(5, 5, true), vec![line(None, '-', " ")], None, 1)
        ),
        ["file"]
    );
}
#[test]
fn no_ranges_seeds_the_whole_file() {
    assert_eq!(seeds(&store(), changed("src/a.rs")), ["file"]);
}
#[test]
fn deleted_and_unindexed_files_are_reported_not_seeded() {
    let mut deleted = changed("gone.rs");
    deleted.status = ChangeStatus::Deleted;
    let r = blast_radius(
        &store(),
        vec![deleted, changed("unknown.rs")],
        "HEAD",
        None,
        false,
    )
    .unwrap();
    assert_eq!(r.deleted, ["gone.rs"]);
    assert_eq!(r.unindexed, ["unknown.rs"]);
    assert!(r.seeds.is_empty());
}
#[test]
fn depth_limit_and_unbounded_walk() {
    let mut s = store();
    s.nodes.extend([
        node("a", "lib/a.rs", "function", "L1-L2"),
        node("b", "lib/b.rs", "function", "L1-L2"),
    ]);
    s.edges
        .extend([edge("a", "inner", false), edge("b", "a", false)]);
    let f = with_hunk(range(4, 4, false), vec![], None, 0);
    let one = blast_radius(&s, vec![f.clone()], "HEAD", Some(1), false).unwrap();
    assert_eq!(
        one.impacted
            .iter()
            .map(|x| x.node.id.as_str())
            .collect::<Vec<_>>(),
        ["a"]
    );
    let all = blast_radius(&s, vec![f], "HEAD", None, false).unwrap();
    assert_eq!(
        all.impacted
            .iter()
            .map(|x| (x.node.id.as_str(), x.depth))
            .collect::<Vec<_>>(),
        [("a", 1), ("b", 2)]
    );
}
#[test]
fn seeds_are_previsited_and_first_reach_wins() {
    let mut s = store();
    s.nodes.push(node("a", "lib/a.rs", "function", "L1-L2"));
    s.edges.extend([
        edge("inner", "inner", false),
        edge("a", "inner", false),
        edge("inner", "a", false),
    ]);
    let r = blast_radius(
        &s,
        vec![with_hunk(range(4, 4, false), vec![], None, 0)],
        "HEAD",
        None,
        false,
    )
    .unwrap();
    assert_eq!(
        r.impacted
            .iter()
            .map(|x| (x.node.id.as_str(), x.depth))
            .collect::<Vec<_>>(),
        [("a", 1)]
    );
}
#[test]
fn questionable_reach_is_marked_and_strict_excludes_it() {
    let mut s = store();
    s.nodes.push(node("a", "lib/a.rs", "function", "L1-L2"));
    s.edges.push(edge("a", "inner", true));
    let f = with_hunk(range(4, 4, false), vec![], None, 0);
    let r = blast_radius(&s, vec![f.clone()], "HEAD", None, false).unwrap();
    assert!(r.impacted[0].questionable);
    let strict = blast_radius(&s, vec![f], "HEAD", None, true).unwrap();
    assert!(strict.strict);
    assert!(strict.impacted.is_empty());
}
#[test]
fn certain_reach_clears_questionable_mark_even_if_longer() {
    let mut s = store();
    s.nodes.extend([
        node("a", "lib/a.rs", "function", "L1-L2"),
        node("b", "lib/b.rs", "function", "L1-L2"),
    ]);
    s.edges.extend([
        edge("a", "inner", true),
        edge("b", "inner", false),
        edge("a", "b", false),
    ]);
    let r = blast_radius(
        &s,
        vec![with_hunk(range(4, 4, false), vec![], None, 0)],
        "HEAD",
        None,
        false,
    )
    .unwrap();
    let a = r.impacted.iter().find(|x| x.node.id == "a").unwrap();
    assert_eq!(a.depth, 1);
    assert!(!a.questionable);
}
#[test]
fn certain_reach_from_another_file_clears_the_mark() {
    // blast.ts:400-401: a dependent is marked only when no changed file's certain walk reaches it.
    let mut s = store();
    s.nodes.extend([
        node("bfile", "src/b.rs", "file", "L1-L9"),
        node("bfn", "src/b.rs", "function", "L1-L5"),
        node("x", "lib/x.rs", "function", "L1-L2"),
    ]);
    s.edges
        .extend([edge("x", "inner", true), edge("x", "bfn", false)]);
    let mut b = changed("src/b.rs");
    let r2 = range(2, 2, false);
    b.ranges.push(r2);
    b.hunks.push(Hunk {
        range: r2,
        lines: vec![],
        shape: None,
        dropped: 0,
    });
    let a = with_hunk(range(4, 4, false), vec![], None, 0);
    let only_a = blast_radius(&s, vec![a.clone()], "HEAD", None, false).unwrap();
    assert!(only_a.impacted[0].questionable);
    let both = blast_radius(&s, vec![a, b], "HEAD", None, false).unwrap();
    assert_eq!(both.impacted.len(), 1);
    assert_eq!(both.impacted[0].node.id, "x");
    assert!(!both.impacted[0].questionable);
    assert_eq!(both.modules[0].from, ["src/a.rs", "src/b.rs"]);
}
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
        &s,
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
    s.incoming.insert(
        "inner".into(),
        ["tests/a.test.ts".into()].into_iter().collect(),
    );
    let f = with_hunk(range(4, 4, false), vec![], None, 0);
    let stale = blast_radius(&s, vec![f.clone()], "HEAD", None, false).unwrap();
    assert_eq!(stale.areas[0].tests, AreaTests::Stale);
    assert_eq!(stale.areas[0].reached, 1);
    let updated =
        blast_radius(&s, vec![f, changed("tests/a.test.ts")], "HEAD", None, false).unwrap();
    assert_eq!(updated.areas[0].tests, AreaTests::Changed);
}
#[test]
fn area_without_tests_is_untested_and_file_seed_is_na() {
    let s = store();
    let r = blast_radius(
        &s,
        vec![with_hunk(range(4, 4, false), vec![], None, 0)],
        "HEAD",
        None,
        false,
    )
    .unwrap();
    assert_eq!(r.areas[0].tests, AreaTests::Untested);
    assert_eq!(r.areas[0].unreached, ["inner"]);
    let r = blast_radius(&s, vec![changed("src/a.rs")], "HEAD", None, false).unwrap();
    assert_eq!(r.areas[0].tests, AreaTests::Na);
}
#[test]
fn areas_coarsen_nested_directories_to_five() {
    let mut s = FakeStore::default();
    let mut files = vec![];
    for name in ["a", "b", "c", "d", "e", "f"] {
        let path = format!("src/{name}/file.rs");
        s.nodes
            .push(node(&format!("file-{name}"), &path, "file", "L1-L9"));
        files.push(changed(&path));
    }
    let r = blast_radius(&s, files, "HEAD", None, false).unwrap();
    assert_eq!(r.areas.len(), 5);
    assert_eq!(r.areas.iter().map(|a| a.files.len()).sum::<usize>(), 6);
    assert!(r
        .areas
        .iter()
        .any(|a| a.key == "src/" && a.files.len() == 2));
}
#[test]
fn area_hubs_rank_behaviour_before_types_then_degree() {
    let mut s = store();
    s.nodes.push(node("type", "src/a.rs", "interface", "L3-L5"));
    s.nodes.push(node("other", "src/a.rs", "function", "L3-L5"));
    s.degrees.insert("inner".into(), 1);
    s.degrees.insert("other".into(), 4);
    s.degrees.insert("type".into(), 99);
    let r = blast_radius(
        &s,
        vec![with_hunk(range(4, 4, false), vec![], None, 0)],
        "HEAD",
        None,
        false,
    )
    .unwrap();
    assert_eq!(r.areas[0].seed_names, ["other", "inner", "type"]);
    assert_eq!(r.areas[0].label, "other");
}
#[test]
fn modules_sort_by_size_then_label() {
    let mut s = store();
    s.nodes.extend([
        node("z", "z/a.rs", "function", "L1-L2"),
        node("a", "a/a.rs", "function", "L1-L2"),
        node("b", "big/a.rs", "function", "L1-L2"),
        node("c", "big/b.rs", "function", "L1-L2"),
    ]);
    s.edges.extend([
        edge("z", "inner", false),
        edge("a", "inner", false),
        edge("b", "inner", false),
        edge("c", "inner", false),
    ]);
    let r = blast_radius(
        &s,
        vec![with_hunk(range(4, 4, false), vec![], None, 0)],
        "HEAD",
        None,
        false,
    )
    .unwrap();
    assert_eq!(
        r.modules
            .iter()
            .map(|m| m.label.as_str())
            .collect::<Vec<_>>(),
        ["b", "a", "z"]
    );
}
