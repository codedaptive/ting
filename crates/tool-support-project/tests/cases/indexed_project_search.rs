use search_sidecar::search_sidecar_path;
use search_writer::SearchWriter;
use shared_model::Language;

use crate::test_project::TestProject;

#[test]
fn no_sidecar_is_none_until_one_is_written() {
    let project = TestProject::new("search", &[("a.rs", Language::Rust, 1)], false);
    let opened = project.open();
    assert!(opened.sidecar().unwrap().is_none());
    let mut writer = SearchWriter::open(opened.graph().store().path()).unwrap();
    writer.rebuild(&[]).unwrap();
    assert!(opened.sidecar().unwrap().is_some());
}

#[test]
fn a_sidecar_that_cannot_be_read_is_an_error() {
    let project = TestProject::new("search-bad", &[("a.rs", Language::Rust, 1)], false);
    let opened = project.open();
    std::fs::write(search_sidecar_path(opened.graph().store().path()), b"not sqlite").unwrap();
    assert!(opened.sidecar().is_err());
}
