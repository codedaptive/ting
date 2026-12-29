// codechi:test zit
use std::sync::Arc;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::source_files::hash_content;
use serde_json::json;
use crate::folder::SparseTop;
use crate::project::test_project::{file_record, TestProject};
use super::files_json;

#[test]
fn files_json_uses_memory_for_hash_and_staleness() {
    let mut record = file_record("a.rs", Language::Rust, 1);
    record.content_hash = hash_content("fn a() {}\n");
    let project = TestProject::with_rows("files-json-source", &[], &[], &[record], false);
    std::fs::write(project.root().join("a.rs"), b"disk contents\n").unwrap();
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("a.rs".into(), b"fn a() {}\n".to_vec()));
    let files = MemoryFileSource::from_fixture(project.root(), &fixture, None, false);
    let opened = project.open().with_file_source(Arc::new(files));
    assert_eq!(files_json(&opened, &SparseTop::Held, &["a.rs"]), json!([{
        "file": "a.rs",
        "hash": "509a0a5b5ce4e59f5039e30a39324342d7a161296bb8eba761983faaeebf6efd",
        "stale": false
    }]));
}
