// codechi:test zit
use std::sync::Arc;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{Language, NodeKind};
use ::source_files::hash_content;
use crate::project::test_project::{file_record, node, TestProject};
use super::answer_of;
use crate::folder::sparse_top_of;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;

#[test]
fn answer_uses_memory_for_hash_and_source() {
    let mut record = file_record("a.rs", Language::Rust, 1);
    record.content_hash = hash_content("fn a() {}\n");
    let symbol = node("a", NodeKind::Function, "a.rs", Language::Rust);
    let project = TestProject::with_rows("answer-source", &[symbol.clone()], &[], &[record], false);
    std::fs::write(project.root().join("a.rs"), b"disk contents\n").unwrap();
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("a.rs".into(), b"fn a() {}\n".to_vec()));
    let files = MemoryFileSource::from_fixture(project.root(), &fixture, None, false);
    let opened = project.open().with_file_source(Arc::new(files));
    let answer = answer_of(&opened, &sparse_top_of(&default_vcs(), opened.root()), &symbol, true).unwrap();
    assert_eq!(answer.hash, "509a0a5b5ce4e59f5039e30a39324342d7a161296bb8eba761983faaeebf6efd");
    assert_eq!(answer.source.as_deref(), Some("fn a() {}\n"));
    assert!(!answer.stale);
}

#[test]
fn answer_of_reads_left_out_source_as_fresh() {
    let mut record = file_record("outside/b.rs", Language::Rust, 1);
    record.content_hash = hash_content("fn old() {}\n");
    let symbol = node("a", NodeKind::Function, "outside/b.rs", Language::Rust);
    let fixture = TestProject::with_rows("answer-sparse-source", &[symbol.clone()], &[], &[record], false);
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
    for (expected_source, expected_stale) in [(Some("fn a() {}\n"), false)] {
        let answer = answer_of(&project, &sparse_top_of(&default_vcs(), project.root()), &symbol, true).unwrap();
        assert_eq!(answer.source.as_deref(), expected_source);
        assert_eq!(answer.stale, expected_stale);
    }
}
