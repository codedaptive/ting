// codechi:test zit
use std::sync::Arc;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use super::test_project::TestProject;

#[test]
fn project_file_source_defaults_to_disk_and_can_be_replaced() {
    let project = TestProject::new("file-source", &[], false);
    let path = project.root().join("a.rs");
    std::fs::write(&path, b"disk").unwrap();
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("a.rs".into(), b"memory".to_vec()));
    let files = MemoryFileSource::from_fixture(project.root(), &fixture, None, false);
    let disk = project.open();
    let memory = project.open().with_file_source(Arc::new(files));
    for (opened, expected) in [(&disk, b"disk".as_slice()), (&memory, b"memory".as_slice())] {
        assert_eq!(opened.file_source().read_file(&path, u64::MAX).unwrap().bytes.as_deref(), Some(expected));
    }
}
