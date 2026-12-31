// codechi:test zit
use super::file_stale;
use crate::folder::sparse_top_of;
use ::shared::git::default_vcs;
use crate::project::test_project::{file_record, TestProject};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::source_files::hash_content;
use std::sync::Arc;

#[test]
fn file_stale_respects_sparse_checkout() {
    let records: Vec<_> = ["inside/a.rs", "outside/b.rs"].into_iter().map(|path| {
        let mut record = file_record(path, Language::Rust, 1);
        record.content_hash = hash_content("fn old() {}\n");
        record
    }).collect();
    let fixture = TestProject::with_rows("file-stale-sparse", &[], &[], &records, false);
    for path in ["inside/a.rs", "outside/b.rs"] {
        let file = fixture.root().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "fn old() {}\n").unwrap();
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
    for path in ["inside/a.rs", "outside/b.rs"] {
        source.files.push((path.into(), b"fn a() {}\n".to_vec()));
    }
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    let project = fixture.open().with_file_source(Arc::new(files));
    let top = sparse_top_of(&default_vcs(), fixture.root());
    for (path, expected) in [("inside/a.rs", true), ("outside/b.rs", false)] {
        assert_eq!(file_stale(&project, &top, path, &fixture.root().join(path)), expected, "{path}");
    }
}
