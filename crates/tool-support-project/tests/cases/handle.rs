use crate::test_project::{file_record, TestProject};
use shared_model::Language;
use std::sync::Arc;
use tool_support_project::open_indexed_project;

#[test]
fn independent_handles() {
    let first = TestProject::new("seam-a", &[("a.rs", Language::Rust, 1)], false);
    let second = TestProject::new("seam-b", &[("b.rs", Language::Rust, 3)], false);
    let a = open_indexed_project(first.root()).unwrap();
    let b = open_indexed_project(second.root()).unwrap();
    assert_eq!(a.graph().counts().unwrap().nodes, 1);
    assert_eq!(b.graph().counts().unwrap().nodes, 3);
    let weak = Arc::downgrade(&a);
    drop(a);
    assert!(weak.upgrade().is_none());
}

#[test]
fn populated_project() {
    let node = search_api::contracts::definition();
    let file = file_record(&node.file_path, Language::Rust, 1);
    let fixture = TestProject::with_rows("project-reads", &[node], &[], &[file], false);
    std::fs::write(fixture.root().join("widget.rs"), b"fn parseWidget() {}").unwrap();
    let handle = open_indexed_project(fixture.root()).unwrap();
    tool_protocol::contracts::populated_project(handle.as_ref(), fixture.root());
    search_api::contracts::reads(handle.search());
}

#[test]
fn overlay_project() {
    use shared::test_support::TempDir;
    use store_location::database_path;
    use graph_api::FileWrites;
    use store_overlay::LayeredStore;
    use store_handle::Store;
    use graph_data::StoreBatch;
    use tool_support_project::open_indexed_project_over;

    let base = TestProject::new("layer-base", &[("base.rs", Language::Rust, 1)], false);
    let top = TempDir::new("layer-top");
    let reader = Store::open_reader(&database_path(base.root())).unwrap();
    let layer = LayeredStore::create(&database_path(&top.path), Box::new(reader)).unwrap();
    let unchanged = open_indexed_project_over(&top.path, &[base.root().to_owned()]).unwrap();
    tool_protocol::contracts::unchanged_overlay(unchanged.as_ref());
    drop(unchanged);
    let node = search_api::contracts::definition();
    let file = file_record(&node.file_path, Language::Rust, 1);
    layer.replace_file_rows(&[], &StoreBatch {
        nodes: &[node], files: &[file], ..Default::default()
    }).unwrap();
    drop(layer);

    let handle = open_indexed_project_over(&top.path, &[base.root().to_owned()]).unwrap();
    tool_protocol::contracts::overlay_project(handle.as_ref());
}

#[test]
fn named_index_does_not_fall_back_to_the_default() {
    use store_location::database_path_in;
    use store_handle::Store;
    use tool_support_project::{open_indexed_project_in, open_indexed_project_over_in, IndexedProject};

    let fixture = TestProject::new("explicit-folder", &[("base.rs", Language::Rust, 1)], true);
    let root = fixture.root();
    let folder = Some("alternate");
    assert!(open_indexed_project_in(root, folder).is_err());
    let db = database_path_in(root, folder);
    Store::open_writer(&db).unwrap().close().unwrap();
    let opened = IndexedProject::open_in(root, folder).unwrap();
    assert_eq!(opened.graph().store().path(), db);
    assert!(opened.sidecar().unwrap().is_none());
    opened.close().unwrap();
    let handle = open_indexed_project_over_in(root, &[], folder).unwrap();
    assert!(!handle.has_base());
    assert_eq!(handle.graph().counts().unwrap().nodes, 0);
    assert!(open_indexed_project_over_in(root, &[root.join("missing")], folder).is_err());
}

#[test]
fn indexed_search() {
    let node = search_api::contracts::documented();
    let file = file_record(&node.file_path, Language::Rust, 1);
    let fixture = TestProject::with_rows("indexed-search", &[node], &[], &[file], true);
    std::fs::write(fixture.root().join("go.mod"), "module example.org/orchard\n").unwrap();
    let handle = open_indexed_project(fixture.root()).unwrap();
    search_api::contracts::indexed(handle.search());
}

#[test]
fn reads_named_layers_in_order_and_detects_a_moved_base() {
    use shared::test_support::TempDir;
    use store_location::database_path_in;
    use store_overlay::LayeredStore;
    use store_handle::Store;
    use graph_data::StoreBatch;
    use tool_support_project::IndexedProject;
    use tool_protocol::ProjectHandle;
    let root = TempDir::new("named-stack");
    let [top, mid, base] = ["top", "middle", "base"].map(|p| root.join(p));
    let folder = Some("other");
    let db = |path: &std::path::Path| database_path_in(path, folder);
    for dir in [&top, &mid, &base] { std::fs::create_dir_all(dir).unwrap(); }
    let base_writer = Store::open_writer(&db(&base)).unwrap();
    base_writer.finish_index_job(&StoreBatch::default(), &[], 1).unwrap();
    base_writer.close().unwrap();
    let reader = Store::open_reader(&db(&base)).unwrap();
    let middle = LayeredStore::create(&db(&mid), Box::new(reader)).unwrap();
    drop(LayeredStore::create(&db(&top), Box::new(middle)).unwrap());
    let bases = [mid.clone(), base.clone()];
    assert!(IndexedProject::open_overlay(&top, &bases).is_err());
    assert!(IndexedProject::open_overlay_in(&base, &[base.clone()], folder).is_err());
    let project = IndexedProject::open_overlay_in(&top, &bases, folder).unwrap();
    let stamps = ProjectHandle::graph(&project).layer_stamps().unwrap();
    assert_eq!(stamps.len(), 3);
    for ((_, state, _), path) in stamps.iter().zip([&top, &mid, &base]) {
        assert_eq!(state.layer.path(), db(path));
    }
    drop(project);
    let writer = Store::open_writer(&db(&base)).unwrap();
    let file = file_record("later.rs", Language::Rust, 1);
    writer.write_batch(&StoreBatch { files: &[file], ..Default::default() }).unwrap();
    writer.close().unwrap();
    let opened = IndexedProject::open_overlay_in(&top, &bases, folder).unwrap();
    let error = ProjectHandle::graph(&opened).counts().unwrap_err();
    assert!(error.to_string().contains("rebuild the overlay"), "{error}");
}
