use project_fake::FakeProject;
use std::path::Path;
use std::sync::Arc;
use tool_protocol::{contracts, ProjectHandle, Projects};
use tool_session_fake::Session;

#[test]
fn empty_session() {
    let session = Session::default();
    contracts::tool_listing(&session, &[]);
    assert!(session.roots().is_empty());
    for root in ["/repo", "/elsewhere"] {
        assert!(session.open(Path::new(root)).is_err());
    }
    assert_eq!(session.roots(), [Path::new("/repo"), Path::new("/elsewhere")]);
}

#[test]
fn projects_by_root_and_folder() {
    let mut session = Session::default();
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
    let mut session = Session::default();
    session.list("node");
    session.list("grep");
    session.list("node");
    contracts::tool_listing(&session, &["node", "grep"]);
}
