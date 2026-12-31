// codechi:test zit
use std::sync::Arc;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::FileSource;
use super::test_project::TestProject;

#[test]
fn project_file_source_arc_shares_the_project_source() {
    let project = TestProject::new("file-source-arc", &[], false);
    let path = project.root().join("a.rs");
    std::fs::write(&path, b"disk").unwrap();
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("a.rs".into(), b"memory".to_vec()));
    let memory: Arc<dyn FileSource> = Arc::new(MemoryFileSource::from_fixture(project.root(), &fixture, None, false));
    for (source, expected) in [(None, b"disk".as_slice()), (Some(memory), b"memory".as_slice())] {
        let opened = match &source {
            Some(files) => project.open().with_file_source(Arc::clone(files)),
            None => project.open(),
        };
        let files = opened.file_source_arc();
        assert_eq!(files.read_file(&path, u64::MAX).unwrap().bytes.as_deref(), Some(expected));
        if let Some(source) = source {
            assert!(Arc::ptr_eq(&source, &files));
        }
    }
}
