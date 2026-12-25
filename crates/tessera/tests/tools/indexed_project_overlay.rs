// codechi:test rit
//! Tool answers over a read-only overlay and its base search sidecar.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use shared::test_support::TempDir;
use shared::{Edge, EdgeKind, FileRecord, Node, NodeKind};
use store::location::{database_path, search_index_file_path};
use store::{FileWrites, LayeredStore, Store, StoreBatch};
use tool_support::project::IndexedProject;

use crate::indexed_repo::fixture_slot::{fixture_slot, FixtureSlot};
use crate::project::{edge, file, node};

struct Fixture {
    _dir: TempDir,
    base: PathBuf,
    overlay: PathBuf,
    synced: PathBuf,
    _slot: FixtureSlot<'static>,
}

fn batch<'a>(nodes: &'a [Node], edges: &'a [Edge], files: &'a [FileRecord]) -> StoreBatch<'a> {
    StoreBatch {
        nodes,
        edges,
        files,
        references: &[],
    }
}

fn index(root: &Path, nodes: &[Node], edges: &[Edge], files: &[FileRecord]) {
    let db = database_path(root);
    let store = Store::open_writer(&db).unwrap();
    store.write_batch(&batch(nodes, edges, files)).unwrap();
    store.close().unwrap();
    let mut search = search::search::corpus::SearchWriter::open(&search_index_file_path(&db)).unwrap();
    search.rebuild(nodes).unwrap();
    let revision = Store::open_reader(&db).unwrap().content_revision().unwrap();
    search.stamp_content_revision(revision).unwrap();
}

fn fixture(label: &str) -> Fixture {
    let slot = fixture_slot();
    let dir = TempDir::new(label);
    let base = dir.path.join("base");
    let overlay = dir.path.join("overlay");
    let synced = dir.path.join("synced");
    std::fs::create_dir_all(&overlay).unwrap();
    let mut base_nodes = vec![
        node("file:base.rs", NodeKind::File, "base.rs", "base.rs", 1),
        node(
            "file:modified.rs",
            NodeKind::File,
            "modified.rs",
            "modified.rs",
            1,
        ),
        node(
            "file:deleted.rs",
            NodeKind::File,
            "deleted.rs",
            "deleted.rs",
            1,
        ),
        node("base", NodeKind::Function, "BaseOnly", "base.rs", 1),
        node(
            "base-caller",
            NodeKind::Function,
            "BaseCaller",
            "base.rs",
            10,
        ),
        node(
            "kept-old",
            NodeKind::Function,
            "KeptUnique",
            "modified.rs",
            1,
        ),
        node(
            "removed",
            NodeKind::Function,
            "RemovedOnly",
            "modified.rs",
            2,
        ),
        node(
            "deleted",
            NodeKind::Function,
            "DeletedOnly",
            "deleted.rs",
            1,
        ),
    ];
    for n in 0..12 {
        base_nodes.push(node(
            &format!("page-{n}"),
            NodeKind::Function,
            &format!("PageNeedleExtra{n}"),
            "base.rs",
            1,
        ));
    }
    for n in 0..4 {
        base_nodes.push(node(
            &format!("shadow-{n}"),
            NodeKind::Function,
            "PageNeedle",
            "modified.rs",
            1,
        ));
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
        node(
            "file:modified.rs",
            NodeKind::File,
            "modified.rs",
            "modified.rs",
            1,
        ),
        node("file:new.rs", NodeKind::File, "new.rs", "new.rs", 1),
        node(
            "kept-new",
            NodeKind::Function,
            "KeptUnique",
            "modified.rs",
            3,
        ),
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
        _slot: slot,
    }
}

fn args(value: Value) -> serde_json::Map<String, Value> {
    value.as_object().unwrap().clone()
}

#[test]
fn zit_overlay_open_refusals() {
    let f = fixture("overlay-refusals");
    let old = f._dir.path.join("old-overlay");
    let old_db = database_path(&old);
    std::fs::create_dir_all(old_db.parent().unwrap()).unwrap();
    std::fs::write(&old_db, b"not a Tessera index").unwrap();
    for (name, overlay, base, expected, path) in [
        (
            "missing-overlay",
            f._dir.path.join("missing"),
            f.base.clone(),
            "no index at",
            f._dir.path.join("missing"),
        ),
        (
            "plain-overlay",
            f.base.clone(),
            f.base.clone(),
            "is not an overlay",
            f.base.clone(),
        ),
        (
            "schema-version",
            old.clone(),
            f.base.clone(),
            "index format version",
            old,
        ),
        (
            "missing-base",
            f.overlay.clone(),
            f._dir.path.join("missing-base"),
            "no index at",
            f._dir.path.join("missing-base"),
        ),
    ] {
        let error = match IndexedProject::open_overlay(&overlay, &[base.clone()]) {
            Ok(_) => panic!(
                "{name}: accepted {} over {}",
                overlay.display(),
                base.display()
            ),
            Err(error) => error,
        };
        assert!(
            error.contains("Could not open the Ting database at"),
            "{name}: {error}"
        );
        assert!(
            error.contains(expected) && error.contains(&database_path(&path).display().to_string()),
            "{name}: {error}"
        );
    }
}

#[test]
fn zit_overlay_answers_callers_and_explore_through_the_opener() {
    use tool_explore::handlers::explore::handle_explore::handle_explore;
    use tool_nav::handlers::callers::handle_callers::handle_callers;
    use tool_support::project::open_indexed_project_over::open_indexed_project_over;
    use tool_support::project::with_indexed_project::with_indexed_project;

    let f = fixture("overlay-opener-tools");
    let handle = open_indexed_project_over(&f.overlay, &[f.base.clone()]).unwrap();
    let (callers, explore) = with_indexed_project(handle.as_ref(), |project| {
        (
            handle_callers(project, &args(json!({"symbol":"KeptUnique"})), None),
            handle_explore(project, &args(json!({"query":"BaseOnly OverlayOnly KeptUnique"})), None),
        )
    }).unwrap();
    for (result, expected) in [
        (callers, &["BaseOnly", "OverlayOnly"][..]),
        (explore, &["BaseOnly", "OverlayOnly", "KeptUnique"][..]),
    ] {
        let answer = &result.content[0].text;
        assert!(!result.is_error, "{answer}");
        for name in expected {
            assert!(answer.contains(name), "missing {name}: {answer}");
        }
        assert!(!answer.contains("RemovedOnly"), "{answer}");
    }
}

#[test]
fn zit_overlay_tools_answer_merged_rows() {
    use tool_explore::handlers::explore::handle_explore::handle_explore;
    use tool_grep::handlers::grep::handle_grep::handle_grep;
    use tool_nav::handlers::{
        callees::handle_callees::handle_callees, callers::handle_callers::handle_callers,
        files::handle_files::handle_files, impact::handle_impact::handle_impact,
    };
    use tool_node::handlers::node::handle_node::handle_node;

    let f = fixture("overlay-tools");
    let project = IndexedProject::open_overlay(&f.overlay, &[f.base.clone()]).unwrap();
    let rows = [
        (
            "explore",
            handle_explore(
                &project,
                &args(json!({"query":"BaseOnly OverlayOnly KeptUnique"})),
                None,
            ),
            vec!["BaseOnly", "OverlayOnly", "KeptUnique"],
        ),
        (
            "node-base",
            handle_node(&project, &args(json!({"symbol":"BaseOnly"})), None),
            vec!["BaseOnly", "base.rs"],
        ),
        (
            "node-overlay",
            handle_node(&project, &args(json!({"symbol":"OverlayOnly"})), None),
            vec!["OverlayOnly", "new.rs"],
        ),
        (
            "node-replaced",
            handle_node(&project, &args(json!({"symbol":"KeptUnique"})), None),
            vec!["KeptUnique", "modified.rs:3"],
        ),
        (
            "callers",
            handle_callers(&project, &args(json!({"symbol":"KeptUnique"})), None),
            vec!["BaseOnly", "OverlayOnly"],
        ),
        (
            "callees",
            handle_callees(&project, &args(json!({"symbol":"KeptUnique"})), None),
            vec!["BaseOnly"],
        ),
        (
            "impact",
            handle_impact(&project, &args(json!({"symbol":"KeptUnique"})), None),
            vec!["BaseOnly", "OverlayOnly"],
        ),
        (
            "files",
            handle_files(&project, &args(json!({"format":"flat"})), None),
            vec!["base.rs", "modified.rs", "new.rs"],
        ),
        (
            "grep",
            handle_grep(&project, &args(json!({"pattern":"marker"})), None),
            vec!["base.rs", "modified.rs", "new.rs"],
        ),
    ];
    for (name, result, visible) in rows {
        let answer = &result.content[0].text;
        assert!(!result.is_error, "{name}: {answer}");
        for token in visible {
            assert!(answer.contains(token), "{name}: missing {token}: {answer}");
        }
        for token in ["RemovedOnly", "DeletedOnly", "deleted.rs"] {
            assert!(
                !answer.contains(token),
                "{name}: unexpected {token}: {answer}"
            );
        }
    }
    for symbol in ["RemovedOnly", "DeletedOnly"] {
        let result = handle_node(&project, &args(json!({"symbol":symbol})), None);
        assert!(
            result.content[0].text.contains(&format!("No symbol \"{symbol}\" found in the index")),
            "node-{symbol}: {}",
            result.content[0].text
        );
    }

    use tool_orphans::orphans::OrphansStore;
    use tool_support::queries_shared::{store_over, ChangeStatus, ChangedFile, LineRange};
    let changed = ChangedFile {
        path: "base.rs".into(),
        status: ChangeStatus::Modified,
        old_path: None,
        ranges: vec![LineRange {
            start: 1,
            end: 1,
            deletion: false,
        }],
        hunks: vec![],
        ranges_unread: false,
    };
    let blast = tool_blast::blast::blast_radius(
        &store_over(project.graph().store()),
        vec![changed],
        "fixture",
        Some(1),
        false,
    )
    .unwrap();
    let blast_ids: BTreeSet<&str> = blast
        .impacted
        .iter()
        .map(|hit| hit.node.id.as_str())
        .collect();
    let orphans = tool_orphans::store::orphans_store_over(project.graph().store());
    let uses = orphans.incoming_uses(&["base".into()]).unwrap();
    let orphan_ids: BTreeSet<&str> = uses.iter().map(|usage| usage.source.as_str()).collect();
    for (name, ids) in [("blast", blast_ids), ("orphans", orphan_ids)] {
        assert!(
            ids.contains("new") && ids.contains("kept-new") && ids.contains("base-caller"),
            "{name}: {ids:?}"
        );
        assert!(
            !ids.contains("removed") && !ids.contains("deleted"),
            "{name}: {ids:?}"
        );
    }
}

#[test]
fn zit_overlay_stack_answers_merged_rows_of_every_layer() {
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

#[test]
fn zit_overlay_search_equals_one_synced_index() {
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

#[test]
fn zit_overlay_stale_layer_search_fails_in_plain_words() {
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
