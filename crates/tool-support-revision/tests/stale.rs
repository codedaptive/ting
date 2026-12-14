use project_fake::{record, FakeProject};
use shared_model::Language;
use tool_protocol::ProjectHandle;
use tool_support_revision::is_stale;

#[test]
fn content_and_presence() {
    let mut project = FakeProject::new("/fixture");
    let file = project.root.join("file.rs");
    let row = record("file.rs", Language::Rust, "�", 0);
    assert!(is_stale(project.sources(), Some(&row), &file));
    project.put("file.rs", [0xff]);
    assert!(is_stale(project.sources(), None, &file));
    assert!(!is_stale(project.sources(), Some(&row), &file));
    project.sources.overwrite(&file, [0], 2000).unwrap();
    assert!(is_stale(project.sources(), Some(&row), &file));
    project.sources.symlink(&file, "/missing");
    assert!(!is_stale(project.sources(), Some(&row), &file));
    assert!(!is_stale(project.sources(), Some(&row), &project.root));
}
