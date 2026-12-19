// codechi:test rit
use ::shared::Language;

use super::test_project::TestProject;

#[test]
fn rit_sidecar_presence_does_not_load_a_reader() {
    for (label, present) in [("with-sidecar", true), ("without-sidecar", false)] {
        let project = TestProject::new(label, &[("a.rs", Language::Rust, 1)], present);
        let opened = project.open();
        assert_eq!(opened.search_sidecar_present(), present, "{label}");
        assert!(opened.search.lock().unwrap().is_empty(), "{label}");
    }
}
