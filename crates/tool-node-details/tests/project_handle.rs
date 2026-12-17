use project_fake::FakeProject;

#[test]
fn childless_node_has_no_outline() {
    let project = FakeProject::new("/fixture");
    let node = search_api::contracts::definition();
    assert!(tool_node_details::container_outline(&project, &node).is_empty());
}

#[test]
fn changed_sources_keep_the_indexed_trail_but_hide_text() {
    use project_fake::test_graph::{source_project, symbol};
    use shared_model::NodeKind;
    use tool_node_details::{format_trail, render_node_section, stale_node_section};

    let mut leaf = symbol("leaf", NodeKind::Function, "leaf", "a.rs", 1);
    assert!(format_trail(&FakeProject::new("/empty"), &leaf).is_empty());
    leaf.signature = Some("fn leaf()".into());
    let caller = symbol("caller", NodeKind::Function, "run", "b.rs", 2);
    let edge = project_fake::edge("caller", "leaf", Default::default(), 8);
    let project = source_project("section", &[("a.rs", "fn leaf() { old(); }"), ("b.rs", "")],
                                 &[leaf.clone(), caller], &[edge]);
    let trail = format_trail(&project, &leaf);
    assert!(trail.contains("run (b.rs:8)"));
    assert!(render_node_section(&project, &leaf, true).contains("old();"));
    assert!(!render_node_section(&project, &leaf, false).contains("old();"));
    project.sources.overwrite(&project.root.join("a.rs"), "fn leaf() { new(); }", 1000).unwrap();
    let stale = stale_node_section(&project, &leaf);
    assert!(stale.contains("changed on disk") && stale.contains("`fn leaf()`"));
    assert!(stale.ends_with(&trail));
    for code in [false, true] {
        let section = render_node_section(&project, &leaf, code);
        assert_eq!(section, stale);
        assert!(!section.contains("old();") && !section.contains("new();"));
    }
    leaf.signature = None;
    assert!(!stale_node_section(&project, &leaf).contains("**Signature:**"));
}
