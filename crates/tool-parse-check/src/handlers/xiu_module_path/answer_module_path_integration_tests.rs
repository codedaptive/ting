// codechi:test zit
use super::answer_module_path;
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::tool_support::project::test_project::{file_record, TestProject};
use serde_json::{json, Value};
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

#[test]
fn answer_module_path_leaves_the_path_out_in_a_flat_sparse_folder() {
    let mut record = file_record("outside/b.rs", Language::Rust, 1);
    record.content_hash = ::source_files::hash_content("fn old() {}\n");
    let fixture = TestProject::with_rows("module-path-flat-sparse", &[], &[], &[record], false);
    fixture.sparse_checkout(
        &[("inside/a.rs", "fn a() {}\n"), ("outside/b.rs", "fn old() {}\n")],
        "inside",
    );
    assert!(!fixture.root().join("outside/b.rs").exists());
    let mut source = FileSourceFixture::contract();
    source.files.push(("outside/b.rs".into(), b"fn old() {}\n".to_vec()));
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    let present = fixture.open().with_file_source(Arc::new(files));
    for (case, project) in [("present", present), ("absent", fixture.open())] {
        let sync = CountingSync(AtomicUsize::new(0));
        let args = json!({"file": "outside/b.rs", "language": "rust"});
        let response = answer_module_path(&project, args.as_object().unwrap(), Some(&sync));
        let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
        assert_eq!(sync.0.load(Ordering::SeqCst), 0, "{case}: {answer}");
        assert_eq!(answer["file"], "outside/b.rs", "{case}: {answer}");
        assert_eq!(answer.get("hash"), Some(&Value::Null), "{case}: {answer}");
        assert_eq!(answer["module_path"], Value::Null, "{case}: {answer}");
        assert_eq!(answer["not_indexed"], ::tool_support::handlers::xiu::NOT_INDEXED, "{case}: {answer}");
        assert_eq!(answer.get("not_found"), None, "{case}: {answer}");
        assert_eq!(answer.get("files"), None, "{case}: {answer}");
    }
}

#[test]
fn answer_module_path_answers_a_left_out_path_from_the_view_in_a_layered_sparse_folder() {
    for (case, stray) in [("absent", false), ("stray file", true)] {
        let base = TestProject::with_rows(
            "module-path-layered-sparse",
            &[],
            &[],
            &[
                file_record("inside/a.rs", Language::Rust, 1),
                file_record("outside/b.rs", Language::Rust, 1),
            ],
            true,
        );
        let top = ::shared::test_support::TempDir::new("module-path-layered-sparse-top");
        for (path, content) in [
            ("inside/a.rs", "pub fn alpha() {}\n"),
            ("outside/b.rs", "pub fn beta() {}\n"),
        ] {
            let file = top.path.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, content).unwrap();
        }
        for args in [
            &["init", "-q"][..],
            &["add", "inside/a.rs", "outside/b.rs"],
            &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture"],
            &["sparse-checkout", "set", "inside"],
        ] {
            let output = std::process::Command::new("git")
                .current_dir(&top.path)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .args(args)
                .output()
                .unwrap();
            assert!(output.status.success(), "{case}: {args:?}: {}", String::from_utf8_lossy(&output.stderr));
        }
        assert!(!top.path.join("outside/b.rs").exists(), "{case}");
        if stray {
            std::fs::create_dir_all(top.path.join("outside")).unwrap();
            std::fs::write(top.path.join("outside/b.rs"), "fn stray() {}\n").unwrap();
        }
        let layer = ::store::LayeredStore::create(
            &::store::location::database_path(&top.path),
            Box::new(::store::Store::open_reader(&::store::location::database_path(base.root())).unwrap()),
        ).unwrap();
        drop(layer);
        let project = ::tool_support::project::IndexedProject::open_overlay(
            &top.path,
            &[base.root().to_path_buf()],
        ).unwrap();
        let sync = CountingSync(AtomicUsize::new(0));
        let args = json!({"file": "outside/b.rs", "language": "rust"});
        let response = answer_module_path(&project, args.as_object().unwrap(), Some(&sync));
        let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
        assert_eq!(sync.0.load(Ordering::SeqCst), 0, "{case}: {answer}");
        assert_eq!(answer["file"], "outside/b.rs", "{case}: {answer}");
        assert_eq!(answer["hash"], "7fbc8b1da7ba5b76ce27687627410e05cf61140493eb33b54e588caf5430e80e", "{case}: {answer}");
        assert_eq!(answer.get("not_indexed"), None, "{case}: {answer}");
    }
}
