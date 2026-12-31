// codechi:test rit
use ::server_core::projects::ProjectHandle;
use ::shared::Language;

use super::test_project::TestProject;

#[test]
fn the_handles_root_is_the_canonical_root() {
    let project = TestProject::new("root", &[("a.rs", Language::Rust, 1)], false);
    let opened = project.open();
    assert_eq!(ProjectHandle::root(&opened), project.root());
}
