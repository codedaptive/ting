// codechi:test zit
use super::{project_as_any, FakeProject, ProjectHandle};
use std::path::Path;
use std::sync::Arc;

struct OtherProject;

impl ProjectHandle for OtherProject {
    fn root(&self) -> &Path {
        Path::new("/other")
    }
}

#[test]
fn a_fake_project_downcasts_back_to_itself() {
    let handle: Arc<dyn ProjectHandle> = Arc::new(FakeProject { root: "/r".into() });
    let fake = project_as_any(&*handle).downcast_ref::<FakeProject>();
    assert_eq!(fake.map(|f| f.root.as_path()), Some(Path::new("/r")));
}

#[test]
fn another_handle_type_does_not_downcast_to_a_fake_project() {
    let handle: Arc<dyn ProjectHandle> = Arc::new(OtherProject);
    assert!(project_as_any(&*handle)
        .downcast_ref::<FakeProject>()
        .is_none());
}
