use graph_data::{IndexCompletion, StoreBatch};
use graph_data::status::INDEX_INCOMPLETE_KEY;
use shared_model::Language;
use std::path::Path;
use std::sync::Arc;
use project_fake::{edge, node, record, Table, FakeProject};
use tool_protocol::{contracts, ProjectHandle, Projects};

#[test]
fn live_views() {
    let root = Path::new("/project");
    let text = "fn parseWidget() {}";
    let nodes = [node("parse", "parseWidget", "function", "rust", "widget.rs", 1)];
    let files = [record("widget.rs", Language::Rust, text, 1)];
    assert_eq!(nodes[0].id, "parse");
    assert_eq!(nodes[0].language, Language::Rust);
    assert_eq!((&nodes[0].file_path[..], nodes[0].start_line), ("widget.rs", 1));
    assert_eq!(files[0].content_hash, source_model::hash_content(text));
    assert_eq!(files[0].size, text.len() as u64);
    let rows = StoreBatch { nodes: &nodes, files: &files, ..Default::default() };
    let mut project = FakeProject::seeded(root, &rows, 1, true).unwrap();
    project.sources.insert(root.join("widget.rs"), text, 1000);
    assert_eq!(project.count_changes(), Some(0));
    project.put("pending.rs", "fn pending() {}");
    contracts::populated_project(&project, root);
    assert!(project.search().has_sidecar());
    project.stamp(INDEX_INCOMPLETE_KEY, "1");
    assert_eq!(project.graph().completion().unwrap(), IndexCompletion::Incomplete);
    assert!(project.finish(&StoreBatch::default()));
    assert!(!project.finish(&rows));
    assert_eq!(project.graph().layer_stamps().unwrap()[0].1.writes, 2);
    assert_eq!(project.graph().counts().unwrap().nodes, 0);
    assert_eq!(project.reader().node_count(), 0);
    assert!(project.search().search_nodes("parse", &[], 1).unwrap().is_empty());
    assert!(project.search().has_sidecar());
}

#[test]
fn first_build() {
    let root = Path::new("/root");
    let project = FakeProject::new(root);
    assert_eq!(project.graph().completion().unwrap(), IndexCompletion::Unrecorded);
    assert!(!project.search().has_sidecar());
    let call = edge("a", "b", serde_json::json!({"confidence":0.5}), 7);
    assert_eq!(call.line, Some(7));
    assert_eq!(call.metadata.as_ref().unwrap()["confidence"], 0.5);
    assert!(project.finish(&StoreBatch { edges: &[call.clone()], ..Default::default() }));
    assert_eq!(project.graph().edges_in("b", &[]).unwrap(), [call]);
    assert_eq!(project.graph().completion().unwrap(), IndexCompletion::Complete);
    let empty = record("empty", Language::Rust, "", 0);
    assert_eq!((empty.size, empty.node_count), (0, 0));
    assert!(edge("a", "b", serde_json::Value::Null, 1).metadata.is_none());
}

#[test]
fn selected_folders() {
    let root = Path::new("/project");
    let mut table = Table::default();
    for path in [root, &root.join("child")] {
        for folder in [None, Some("other")] {
            table.register(folder, Arc::new(FakeProject::new(path)));
        }
    }
    assert!(table.root_probe().initialized(root, None));
    assert!(!table.root_probe().initialized(root, Some("bad")));
    assert!(table.opens.lock().unwrap().is_empty());
    contracts::projects(&table, root);
    assert_eq!(table.opens.lock().unwrap().last().unwrap(), &(root.join("closed"), None));
    let replacement: Arc<dyn ProjectHandle> = Arc::new(FakeProject::new(root));
    let other = table.open_in(root, Some("other")).unwrap();
    table.register(None, replacement.clone());
    assert!(Arc::ptr_eq(&other, &table.open_in(root, Some("other")).unwrap()));
    assert!(Arc::ptr_eq(&replacement, &table.open(root).unwrap()));
}

#[test]
fn observed_reads() {
    use graph_api::{EdgeReads, FileWrites, NodeReads};
    use project_fake::Observed;
    graph_api::contract::node_reads(Observed::default);
    graph_api::contract::edge_reads(Observed::default);
    let seeded = Observed {
        nodes: vec![node("a", "a", "function", "rust", "a.rs", 1)],
        ..Default::default()
    };
    assert!(seeded.node_by_id("a").unwrap().is_some());
    seeded.delete_file_rows("a.rs").unwrap();
    assert!(seeded.node_by_id("a").unwrap().is_none());
    let reads = Observed {
        fail_file: true, fail_ids: true, fail_name: true, fail_edges: true,
        ..Default::default()
    };
    assert!(reads.nodes_by_name("a").is_err());
    assert!(reads.nodes_by_file("a.rs").is_err());
    assert!(reads.nodes_by_ids(&["a"]).is_err());
    assert!(reads.edges_of_kind(&[]).is_err());
    assert!(reads.edges_into(&["a"], &[shared_model::EdgeKind::Calls]).unwrap().is_empty());
    assert_eq!(reads.frontiers.borrow().as_slice(), [vec!["a"]]);
    assert_eq!(reads.batches.borrow().as_slice(), [vec!["a"]]);
}

#[test]
fn working_copy() {
    let tmp = shared::test_support::TempDir::new("working-edit");
    let mut project = FakeProject::new(&tmp.path);
    for bytes in [b"old", b"new"] {
        project.put("edit", bytes);
        let file = tmp.join("edit");
        assert!(!file.exists());
        assert_eq!(project.sources().read_bounded_source(&file).unwrap().bytes.unwrap(), bytes);
        assert!(project.graph().file_by_path("edit").unwrap().is_none());
    }
}

#[test]
fn pending_edit() {
    use project_fake::session::{pending_call, revert_edit, RecordingSync};
    use tool_protocol::{FreshSync, FreshSyncError};
    let tmp = shared::test_support::TempDir::new("pending");
    let root = tmp.path.as_path();
    let (call, project) = pending_call(root, serde_json::json!({"fresh":true}));
    assert_eq!(call.args["fresh"], true);
    assert_eq!(call.anchor.root, root);
    let handle = call.projects.open(root).unwrap();
    assert_eq!(handle.count_changes(), Some(1));
    let restore = project_fake::session::restore_pending(&project);
    assert!(restore(&root.join("absent")).is_err());
    assert_eq!(restore(root), Ok(1));
    assert_eq!(handle.count_changes(), Some(0));
    std::fs::write(root.join("pending.rs"), "edit").unwrap();
    let sync = RecordingSync::new(revert_edit);
    contracts::fresh_sync::done(&sync, root, std::time::Duration::ZERO, Ok(1));
    assert_eq!(*sync.roots.lock().unwrap(), [root]);
    contracts::fresh_sync::immediate(&sync, root, Ok(0));
    std::fs::create_dir(root.join("pending.rs")).unwrap();
    assert!(matches!(sync.sync_now(root), Err(FreshSyncError::Failed(_))));
}
