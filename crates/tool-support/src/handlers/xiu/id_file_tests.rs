// codechi:test zit
use std::sync::Arc;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use crate::project::test_project::TestProject;
use super::id_file;

#[test]
fn id_file_finds_an_unindexed_file_in_memory() {
    let project = TestProject::new("id-file-source", &[], false);
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("only-memory.rs".into(), b"fn a() {}".to_vec()));
    let files = MemoryFileSource::from_fixture(project.root(), &fixture, None, false);
    let opened = project.open().with_file_source(Arc::new(files));
    let (id, path) = id_file(&opened, "only-memory.rs::a").unwrap();
    assert_eq!(id.file, "only-memory.rs");
    assert_eq!(id.qualified_name, "a");
    assert_eq!(path, Some(project.root().join("only-memory.rs")));
}
