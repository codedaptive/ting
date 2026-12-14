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
            session.register(folder, handle.clone());
            assert!(Arc::ptr_eq(&handle, &session.open_in(path, folder).unwrap()));
        }
    }
    contracts::projects(&session, root);
    let named = session.open_in(root, Some("other")).unwrap();
    assert!(!Arc::ptr_eq(&named, &session.open(root).unwrap()));
    session.register(None, named.clone());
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
    table.register(Some("named"), Arc::new(FakeProject::new(root.join("indexed"))));
    table.register(None, Arc::new(FakeProject::new(root.join("other"))));
    contracts::selection(&table, root, Some("named"));
    assert!(table.roots().is_empty());
}

#[test]
fn linked_and_nested_checkouts() {
    let mut table = Table::default();
    let root = Path::new("/main");
    for (tree, store) in [("/main", "/git"), ("/linked", "/git"), ("/main/nested", "/other")] {
        table.roots.checkouts.insert(tree.into(), Some(store.into()));
    }
    let probe = table.root_probe();
    assert_eq!(probe.common_dir(root), probe.common_dir(Path::new("/linked")));
    assert_ne!(probe.common_dir(root), probe.common_dir(&root.join("nested")));
    assert_eq!(probe.worktree(&root.join("nested/file")), Some(root.join("nested")));
}
