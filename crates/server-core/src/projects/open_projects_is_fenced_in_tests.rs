// codechi:test zut
use super::{OpenProjects, open_fake_project};
use std::path::Path;

#[test]
fn fence_matches_only_its_root_and_folder() {
    let projects = OpenProjects::new(open_fake_project(), None);
    let root = Path::new("/repo");
    projects.release_fenced_in(root, Some(".other"), || {
        assert!(projects.is_fenced_in(root, Some(".other")));
        assert!(!projects.is_fenced_in(root, None));
        assert!(!projects.is_fenced_in(Path::new("/else"), Some(".other")));
    });
    assert!(!projects.is_fenced_in(root, Some(".other")));
}
