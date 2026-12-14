use project_fake::FakeProject;
use std::path::Path;
use std::sync::Arc;
use tool_protocol::{contracts, ProjectHandle, Projects};
use project_fake::Table;

#[test]
fn empty_session() {
    let session = Table::default();
    contracts::tool_listing(&session, &[]);
    assert!(session.roots().is_empty());
    for root in ["/repo", "/elsewhere"] {
        assert!(session.open(Path::new(root)).is_err());
    }
    assert_eq!(session.roots(), [Path::new("/repo"), Path::new("/elsewhere")]);
}

#[test]
fn projects_by_root_and_folder() {
    let mut session = Table::default();
    let root = Path::new("/repo");
    for path in [root, &root.join("child")] {
        for folder in [None, Some("other")] {
            let handle: Arc<dyn ProjectHandle> = Arc::new(FakeProject::new(path));
            session.insert(handle.clone(), folder);
            assert!(Arc::ptr_eq(&handle, &session.open_in(path, folder).unwrap()));
        }
    }
    contracts::projects(&session, root);
    let named = session.open_in(root, Some("other")).unwrap();
    assert!(!Arc::ptr_eq(&named, &session.open(root).unwrap()));
    session.insert(named.clone(), None);
    assert!(Arc::ptr_eq(&named, &session.open(root).unwrap()));
}

#[test]
fn listed_tools() {
    let mut session = Table::default();
    session.list("node");
    session.list("grep");
    session.list("node");
    contracts::tool_listing(&session, &["node", "grep"]);
}

#[test]
fn selects_only_the_serving_folder_without_opening() {
    let mut table = Table::default();
    let root = Path::new("/repo");
    table.folder = Some("named".into());
    table.insert(Arc::new(FakeProject::new(root.join("indexed"))), Some("named"));
    table.insert(Arc::new(FakeProject::new(root.join("other"))), None);
    contracts::selection(&table, root, Some("named"));
    assert!(table.roots().is_empty());
}

#[test]
fn linked_and_nested_checkouts() {
    let mut table = Table::default();
    let root = Path::new("/main");
    table.insert(Arc::new(FakeProject::new(root)), None);
    for (tree, store) in [("/main", "/git"), ("/linked", "/git"), ("/main/nested", "/other")] {
        table.worktrees.insert(tree.into(), store.into());
    }
    let anchor = tool_protocol::RepoAnchor { launch_dir: root.into(), root: root.into(), common_dir: Some("/git".into()) };
    let linked = Path::new("/linked");
    let nested = root.join("nested");
    assert!(table.admission(&anchor, linked).is_none());
    assert!(table.admission(&anchor, &nested).is_some());
    assert_eq!(table.mismatch(linked, root).unwrap().worktree_root, linked);
    assert!(table.mismatch(&nested, root).is_none());
    assert!(table.select_index(&nested, true).is_none());
    assert_eq!(table.select_index(&nested, false).as_deref(), Some(root));
}
