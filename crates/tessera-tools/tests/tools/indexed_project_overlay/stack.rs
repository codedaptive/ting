use search_api::SearchRead;
use super::*;

pub(super) fn zit_overlay_stack_answers_merged_rows_of_every_layer() {
    use tool_nav::handlers::callers::handle_callers::handle_callers;
    use tool_node::handlers::node::handle_node::handle_node;

    let f = fixture("overlay-stack");
    let top = f._dir.path.join("top");
    std::fs::create_dir_all(&top).unwrap();
    std::fs::write(top.join("top.rs"), "fn TopOnly() { KeptUnique(); }\n").unwrap();
    let layer = LayeredStore::create(
        &database_path(&top),
        Box::new(LayeredStore::open_reader(
            &database_path(&f.overlay),
            Box::new(Store::open_reader(&database_path(&f.base)).unwrap()),
        ).unwrap()),
    ).unwrap();
    let nodes = [
        node("file:top.rs", NodeKind::File, "top.rs", "top.rs", 1),
        node("top", NodeKind::Function, "TopOnly", "top.rs", 1),
    ];
    layer.write_batch(&batch(
        &nodes,
        &[edge("top", "kept-new", EdgeKind::Calls, Some(1))],
        &[file("top.rs")],
    )).unwrap();
    drop(layer);

    let project = IndexedProject::open_overlay(&top, &[f.overlay.clone(), f.base.clone()]).unwrap();
    let result = handle_callers(&project, &args(json!({"symbol":"KeptUnique"})), None);
    let answer = &result.content[0].text;
    assert!(!result.is_error, "{answer}");
    for name in ["BaseOnly", "OverlayOnly", "TopOnly"] {
        assert!(answer.contains(name), "missing {name}: {answer}");
        let result = handle_node(&project, &args(json!({"symbol":name})), None);
        assert!(!result.is_error && result.content[0].text.contains(name), "{name}: {}", result.content[0].text);
    }
    for name in ["RemovedOnly", "DeletedOnly"] {
        assert!(!answer.contains(name), "unexpected {name}: {answer}");
        let result = handle_node(&project, &args(json!({"symbol":name})), None);
        assert!(result.content[0].text.contains(&format!("No symbol \"{name}\" found in the index")), "{name}: {}", result.content[0].text);
    }
    let hits = project.search_nodes("TopOnly", &[], 100).unwrap();
    assert!(hits.iter().any(|hit| hit.node.id == "top"), "{hits:?}");
}

pub(super) fn zit_overlay_search_equals_one_synced_index() {
    let f = fixture("overlay-search");
    let overlay = IndexedProject::open_overlay(&f.overlay, &[f.base.clone()]).unwrap();
    let synced = IndexedProject::open(&f.synced).unwrap();
    for (query, expected) in [
        ("KeptUnique", vec!["kept-new"]),
        ("OverlayOnly", vec!["new"]),
        ("RemovedOnly", vec![]),
        ("DeletedOnly", vec![]),
    ] {
        let ids = |project: &IndexedProject| -> BTreeSet<String> {
            project
                .search_nodes(query, &[], 100)
                .unwrap()
                .into_iter()
                .map(|hit| hit.node.id)
                .collect()
        };
        let expected: BTreeSet<String> = expected.into_iter().map(str::to_string).collect();
        assert_eq!(ids(&overlay), expected, "{query}");
        assert_eq!(ids(&overlay), ids(&synced), "{query}");
    }
    let base = IndexedProject::open(&f.base).unwrap();
    let base_hits = base.search_nodes("PageNeedle", &[], 100).unwrap();
    assert!(base_hits.len() > 3, "page-base-full: {base_hits:?}");
    let base_page = base.search_nodes("PageNeedle", &[], 3).unwrap();
    assert_eq!(base_page.len(), 3, "page-base-shadowed: {base_page:?}");
    assert!(
        base_page
            .iter()
            .all(|hit| hit.node.id.starts_with("shadow-")),
        "page-base-shadowed: {base_page:?}"
    );
    let full: BTreeSet<String> = synced
        .search_nodes("PageNeedle", &[], 100)
        .unwrap()
        .into_iter()
        .map(|hit| hit.node.id)
        .collect();
    let overlay_full: BTreeSet<String> = overlay
        .search_nodes("PageNeedle", &[], 100)
        .unwrap()
        .into_iter()
        .map(|hit| hit.node.id)
        .collect();
    assert_eq!(overlay_full, full, "page-full-set");
    for (name, project) in [("overlay", &overlay), ("synced", &synced)] {
        let hits = project.search_nodes("PageNeedle", &[], 3).unwrap();
        assert_eq!(hits.len(), 3, "page-{name}: {hits:?}");
        assert!(
            hits.iter().any(|hit| hit.node.id == "page-new"),
            "page-{name}: {hits:?}"
        );
        assert!(
            hits.iter()
                .all(|hit| !hit.node.id.starts_with("shadow-") && full.contains(&hit.node.id)),
            "page-{name}: {hits:?}"
        );
    }
}

pub(super) fn zit_overlay_stale_layer_search_fails_in_plain_words() {
    let f = fixture("overlay-stale");
    let writer = Store::open_writer(&database_path(&f.base)).unwrap();
    let nodes = [node("later", NodeKind::Function, "Later", "later.rs", 1)];
    writer
        .write_batch(&batch(&nodes, &[], &[file("later.rs")]))
        .unwrap();
    writer.close().unwrap();
    let project = IndexedProject::open_overlay(&f.overlay, &[f.base.clone()]).unwrap();
    let search_error = project.search_nodes("KeptUnique", &[], 10).unwrap_err();
    assert!(
        search_error.contains("rebuild the overlay"),
        "{search_error}"
    );
}
