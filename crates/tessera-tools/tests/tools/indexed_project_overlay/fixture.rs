use super::*;

pub(super) fn fixture(label: &str) -> Fixture {
    let dir = TempDir::new(label);
    let base = dir.path.join("base");
    let overlay = dir.path.join("overlay");
    let synced = dir.path.join("synced");
    std::fs::create_dir_all(&overlay).unwrap();
    let mut base_nodes = vec![
        node("file:base.rs", NodeKind::File, "base.rs", "base.rs", 1),
        node("file:modified.rs", NodeKind::File, "modified.rs", "modified.rs", 1),
        node("file:deleted.rs", NodeKind::File, "deleted.rs", "deleted.rs", 1),
        node("base", NodeKind::Function, "BaseOnly", "base.rs", 1),
        node("base-caller", NodeKind::Function, "BaseCaller", "base.rs", 10),
        node("kept-old", NodeKind::Function, "KeptUnique", "modified.rs", 1),
        node("removed", NodeKind::Function, "RemovedOnly", "modified.rs", 2),
        node("deleted", NodeKind::Function, "DeletedOnly", "deleted.rs", 1),
    ];
    for n in 0..12 {
        base_nodes.push(node(&format!("page-{n}"), NodeKind::Function, &format!("PageNeedleExtra{n}"), "base.rs", 1));
    }
    for n in 0..4 {
        base_nodes.push(node(&format!("shadow-{n}"), NodeKind::Function, "PageNeedle", "modified.rs", 1));
    }
    let base_edges = vec![
        edge("base-caller", "base", EdgeKind::Calls, Some(10)),
        edge("base", "kept-old", EdgeKind::Calls, Some(1)),
        edge("deleted", "base", EdgeKind::Calls, Some(1)),
        edge("removed", "base", EdgeKind::Calls, Some(2)),
    ];
    let base_files = [file("base.rs"), file("modified.rs"), file("deleted.rs")];
    index(&base, &base_nodes, &base_edges, &base_files);

    let new_nodes = vec![
        node("file:modified.rs", NodeKind::File, "modified.rs", "modified.rs", 1),
        node("file:new.rs", NodeKind::File, "new.rs", "new.rs", 1),
        node("kept-new", NodeKind::Function, "KeptUnique", "modified.rs", 3),
        node("new", NodeKind::Function, "OverlayOnly", "new.rs", 1),
        node("page-new", NodeKind::Function, "PageNeedle", "new.rs", 2),
    ];
    let new_edges = vec![
        edge("base", "kept-new", EdgeKind::Calls, Some(1)),
        edge("new", "kept-new", EdgeKind::Calls, Some(1)),
        edge("new", "base", EdgeKind::Calls, Some(1)),
        edge("kept-new", "base", EdgeKind::Calls, Some(3)),
    ];
    let new_files = [file("modified.rs"), file("new.rs")];
    let mut replacement_files = new_files.clone();
    replacement_files[0].content_hash = "modified-overlay".into();
    let layer = LayeredStore::create(
        &database_path(&overlay),
        Box::new(Store::open_reader(&database_path(&base)).unwrap()),
    )
    .unwrap();
    layer
        .replace_file_rows(
            &["modified.rs"],
            &batch(&new_nodes, &new_edges, &replacement_files),
        )
        .unwrap();
    layer.delete_file_rows("deleted.rs").unwrap();
    drop(layer);

    let mut final_nodes: Vec<Node> = base_nodes
        .into_iter()
        .filter(|n| n.file_path == "base.rs")
        .collect();
    final_nodes.extend(new_nodes);
    let mut final_edges = new_edges.clone();
    final_edges.push(edge("base-caller", "base", EdgeKind::Calls, Some(10)));
    index(
        &synced,
        &final_nodes,
        &final_edges,
        &[
            file("base.rs"),
            replacement_files[0].clone(),
            file("new.rs"),
        ],
    );
    for (path, text) in [
        ("base.rs", "fn BaseOnly() { KeptUnique(); } // marker\n"),
        (
            "modified.rs",
            "// overlay version\n\nfn KeptUnique() { BaseOnly(); } // marker\n",
        ),
        (
            "new.rs",
            "fn OverlayOnly() { KeptUnique(); } // marker\nfn PageNeedle() {}\n",
        ),
        ("deleted.rs", "fn DeletedOnly() {} // marker\n"),
    ] {
        std::fs::write(overlay.join(path), text).unwrap();
    }
    Fixture {
        _dir: dir,
        base,
        overlay,
        synced,
    }
}
