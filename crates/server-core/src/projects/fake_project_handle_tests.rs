// codechi:test zit
use super::{FakeProject, ProjectHandle};
use std::path::Path;

#[test]
fn a_fake_project_names_its_root() {
    let p = FakeProject { root: "/r".into() };
    assert_eq!(p.root(), Path::new("/r"));
}
