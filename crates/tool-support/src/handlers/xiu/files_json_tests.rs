// codechi:test zit
use std::sync::Arc;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::source_files::hash_content;
use serde_json::json;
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
    assert_eq!(files_json(&opened, &["a.rs"]), json!([{
        "file": "a.rs",
        "hash": "509a0a5b5ce4e59f5039e30a39324342d7a161296bb8eba761983faaeebf6efd",
        "stale": false
    }]));
}

#[test]
fn files_json_reads_left_out_source_without_marking_it_stale() {
    let mut record = file_record("outside/b.rs", Language::Rust, 1);
    record.content_hash = hash_content("fn old() {}\n");
    let fixture = TestProject::with_rows("files-json-sparse", &[], &[], &[record], false);
    for (path, content) in [("inside/a.rs", "fn a() {}\n"), ("outside/b.rs", "fn old() {}\n")] {
        let file = fixture.root().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
    }
    for args in [
        &["init", "-q"][..],
        &["add", "inside/a.rs", "outside/b.rs"],
        &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture"],
        &["sparse-checkout", "set", "inside"],
    ] {
        let output = std::process::Command::new("git").current_dir(fixture.root()).env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null").args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    }
    assert!(!fixture.root().join("outside/b.rs").exists());
    let mut source = FileSourceFixture::contract();
    source.files.push(("outside/b.rs".into(), b"fn a() {}\n".to_vec()));
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    let project = fixture.open().with_file_source(Arc::new(files));
    for (path, hash, stale) in [("outside/b.rs", "509a0a5b5ce4e59f5039e30a39324342d7a161296bb8eba761983faaeebf6efd", false)] {
        assert_eq!(files_json(&project, &[path]), json!([{"file": path, "hash": hash, "stale": stale}]));
    }
}
