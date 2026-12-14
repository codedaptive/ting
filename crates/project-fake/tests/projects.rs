use project_fake::{open_fake_project, Table};
use std::path::Path;
use tool_protocol::contracts;

#[test]
fn opens() {
    for root in [Path::new("/repo"), Path::new("/another/root")] {
        let mut table = Table::at(root);
        for folder in [None, Some("other")] {
            table.register(folder, open_fake_project()(&root.join("child")).unwrap());
        }
        contracts::projects(&table, root);
    }
}

#[test]
fn fake_handle() {
    for root in [Path::new(""), Path::new("/missing/path")] {
        let handle = open_fake_project()(root).unwrap();
        contracts::project_handle(handle.as_ref(), root);
    }
}

#[test]
fn populated_project() {
    let root = Path::new("/fixture");
    let node = search_api::contracts::definition();
    let rows = graph_api::StoreBatch { nodes: &[node], ..Default::default() };
    let mut project = project_fake::FakeProject::with_rows(root, &rows).unwrap();
    project.sources.insert(root.join("widget.rs"), b"fn parseWidget() {}", 1000);
    contracts::populated_project(&project, root);
}

#[test]
fn close_waits_for_last_reference() {
    use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
    let closed = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&closed);
    let project = Arc::new(project_fake::FakeProject::new("root").on_close(move || {
        flag.store(true, Ordering::SeqCst);
    }));
    let last = Arc::clone(&project);
    drop(project);
    assert!(!closed.load(Ordering::SeqCst));
    drop(last);
    assert!(closed.load(Ordering::SeqCst));
}

#[test]
fn overlay_project() {
    let rows = graph_api::StoreBatch { nodes: &[search_api::contracts::definition()], ..Default::default() };
    let project = project_fake::FakeProject::with_rows("/fixture", &rows).unwrap()
        .over_base(Default::default(), vec![rows.nodes[0].id.clone()]);
    contracts::overlay_project(&project);
    assert!(project.finish(&rows));
    contracts::overlay_project(&project);
    assert_eq!(tool_protocol::ProjectHandle::graph(&project).layer_stamps().unwrap().len(), 2);
}

#[test]
fn unchanged_overlay() {
    contracts::unchanged_overlay(&project_fake::FakeProject::new("/fixture").over_base(Default::default(), vec![]));
}

#[test]
fn failed_search() {
    use tool_protocol::ProjectHandle;
    let mut project = project_fake::FakeProject::new("/fixture");
    for published in [false, true] {
        if published { assert!(project.finish(&Default::default())); }
        assert!(project.search().context_search_nodes("widget", &[], 1).unwrap().is_empty());
        project.search_mut().fail_context_search("search unavailable");
        assert_eq!(project.search().context_search_nodes("widget", &[], 1).unwrap_err(), "search unavailable");
    }
}
