// codechi:test zut
use super::open_fake_project;
use std::path::Path;

#[test]
fn opens_any_root_as_a_handle_naming_it() {
    let handle = (open_fake_project())(Path::new("/r")).unwrap();
    assert_eq!(handle.root(), Path::new("/r"));
}
