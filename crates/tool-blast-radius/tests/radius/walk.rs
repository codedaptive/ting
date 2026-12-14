use super::*;

#[test]
fn depth_limit_and_unbounded_walk() {
    let mut s = store();
    s.nodes.extend([
        node("a", "lib/a.rs", "function", "L1-L2"),
        node("b", "lib/b.rs", "function", "L1-L2"),
    ]);
    s.edges.extend([edge("a", "inner", false), edge("b", "a", false)]);
    let f = with_hunk(range(4, 4, false), vec![], None, 0);
    let one = blast_radius(&store_over(&s), vec![f.clone()], "HEAD", Some(1), false).unwrap();
    assert_eq!(
        one.impacted.iter().map(|x| x.node.id.as_str()).collect::<Vec<_>>(),
        ["a"]
    );
    let all = blast_radius(&store_over(&s), vec![f], "HEAD", None, false).unwrap();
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
        &store_over(&s),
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
    let r = blast_radius(&store_over(&s), vec![f.clone()], "HEAD", None, false).unwrap();
    assert!(r.impacted[0].questionable);
    let strict = blast_radius(&store_over(&s), vec![f], "HEAD", None, true).unwrap();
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
        &store_over(&s),
        vec![with_hunk(range(4, 4, false), vec![], None, 0)],
        "HEAD",
        None,
        false,
    )
    .unwrap();
    let a = r.impacted.iter().find(|x| x.node.id == "a").unwrap();
    // Both walks share the same frontiers. The third level discovers no new node.
    assert_eq!(s.frontiers.borrow().as_slice(), [vec!["inner"], vec!["a", "b"], vec!["a"]]);
    assert_eq!(s.batches.borrow().iter().filter(|ids| !ids.is_empty()).count(), 5);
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
    s.edges.extend([edge("x", "inner", true), edge("x", "bfn", false)]);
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
    let only_a = blast_radius(&store_over(&s), vec![a.clone()], "HEAD", None, false).unwrap();
    assert!(only_a.impacted[0].questionable);
    let both = blast_radius(&store_over(&s), vec![a, b], "HEAD", None, false).unwrap();
    assert_eq!(both.impacted.len(), 1);
    assert_eq!(both.impacted[0].node.id, "x");
    assert!(!both.impacted[0].questionable);
    assert_eq!(both.modules[0].from, ["src/a.rs", "src/b.rs"]);
}
