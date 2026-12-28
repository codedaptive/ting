// codechi:test zit
use super::answer_module_path;
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::tool_support::project::test_project::{file_record, TestProject};
use serde_json::json;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct CountingSync(AtomicUsize);

impl FreshSync for CountingSync {
    fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(0)
    }
}

#[test]
fn answer_module_path_does_not_sync_left_out_files() {
    let mut record = file_record("outside/b.rs", Language::Rust, 1);
    record.content_hash = ::source_files::hash_content("fn old() {}\n");
    let fixture = TestProject::with_rows("module-path-sparse", &[], &[], &[record], false);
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
    source.files.push(("inside/a.rs".into(), b"fn a() {}\n".to_vec()));
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    let project = fixture.open().with_file_source(Arc::new(files));
    for (path, expected_syncs) in [("outside/b.rs", 0), ("inside/a.rs", 1)] {
        let sync = CountingSync(AtomicUsize::new(0));
        let args = json!({"file": path, "language": "rust"});
        answer_module_path(&project, args.as_object().unwrap(), Some(&sync));
        assert_eq!(sync.0.load(Ordering::SeqCst), expected_syncs, "{path}");
    }
}

#[test]
fn answer_module_path_does_not_sync_unrecorded_left_out_files() {
    let fixture = TestProject::with_rows("module-path-sparse-unrecorded", &[], &[], &[], false);
    fixture.sparse_checkout(&[("inside/a.rs", "fn a() {}\n")], "inside");
    std::fs::create_dir_all(fixture.root().join("outside")).unwrap();
    std::fs::write(fixture.root().join("outside/c.rs"), "fn c() {}\n").unwrap();
    let mut source = FileSourceFixture::contract();
    source.files.push(("outside/c.rs".into(), b"fn c() {}\n".to_vec()));
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    let project = fixture.open().with_file_source(Arc::new(files));
    for (path, expected_syncs) in [("outside/c.rs", 0)] {
        let sync = CountingSync(AtomicUsize::new(0));
        let args = json!({"file": path, "language": "rust"});
        answer_module_path(&project, args.as_object().unwrap(), Some(&sync));
        assert_eq!(sync.0.load(Ordering::SeqCst), expected_syncs, "{path}");
    }
}
