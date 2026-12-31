// codechi:test zit
#[cfg(unix)]
#[test]
fn zit_on_disk_keys_a_file_under_a_symlinked_root() {
    use super::super::answer_imports::on_disk;
    use ::shared::test_support::TempDir;
    use ::source_files::DiskFileSource;

    let tmp = TempDir::new("imports-on-disk");
    std::fs::create_dir_all(tmp.join("real/src")).unwrap();
    std::fs::write(tmp.join("real/src/a.rs"), "fn alpha() {}\n").unwrap();
    std::os::unix::fs::symlink(tmp.join("real"), tmp.join("link")).unwrap();

    let rows = [
        ("symlinked root", tmp.join("link")),
        ("real root", tmp.join("real")),
    ];
    for (case, root) in rows {
        let found = on_disk(&DiskFileSource, &root, "src/a.rs");
        let (rel, bytes) = found
            .map(|(_, rel, bytes)| (rel, bytes))
            .unwrap_or_default();
        assert_eq!(rel, "src/a.rs", "{case}: rel");
        assert_eq!(bytes, b"fn alpha() {}\n", "{case}: bytes");
    }
}

#[test]
fn answer_imports_leaves_the_path_out_in_a_flat_sparse_folder() {
    use super::super::answer_imports;
    use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
    use ::shared::Language;
    use ::tool_support::checkpoint::{BudgetedSync, FreshBudget};
    use ::tool_support::project::test_project::{file_record, TestProject};
    use serde_json::{json, Value};
    use std::sync::Arc;

    let mut record = file_record("outside/b.rs", Language::Rust, 1);
    record.content_hash = ::source_files::hash_content("fn old() {}\n");
    let fixture = TestProject::with_rows("imports-sparse-source", &[], &[], &[record], false);
    for (path, content) in [
        ("inside/a.rs", "fn a() {}\n"),
        ("outside/b.rs", "fn old() {}\n"),
    ] {
        let file = fixture.root().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
    }
    for args in [
        &["init", "-q"][..],
        &["add", "inside/a.rs", "outside/b.rs"],
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
        &["sparse-checkout", "set", "inside"],
    ] {
        let output = std::process::Command::new("git")
            .current_dir(fixture.root())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert!(!fixture.root().join("outside/b.rs").exists());
    let mut source = FileSourceFixture::contract();
    source
        .files
        .push(("outside/b.rs".into(), b"fn a() {}\n".to_vec()));
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    let project = fixture.open().with_file_source(Arc::new(files));
    struct CountingSync(std::sync::atomic::AtomicUsize);
    impl ::server_core::protocol::FreshSync for CountingSync {
        fn sync_now(
            &self,
            _: &std::path::Path,
        ) -> Result<usize, ::server_core::protocol::FreshSyncError> {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(0)
        }
    }
    for (case, project) in [("present", project), ("absent", fixture.open())] {
        let sync = CountingSync(std::sync::atomic::AtomicUsize::new(0));
        let args = json!({"file": "outside/b.rs"});
        let response = answer_imports(
            &project,
            args.as_object().unwrap(),
            Some(BudgetedSync {
                sync: &sync,
                budget: FreshBudget::start(30_000),
            }),
        );
        let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
        assert_eq!(
            sync.0.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "{case}"
        );
        assert_eq!(answer["file"], "outside/b.rs", "{case}");
        assert_eq!(answer.get("hash"), Some(&Value::Null), "{case}");
        assert_eq!(answer["stale"], false, "{case}");
        assert_eq!(
            answer["not_indexed"],
            ::tool_support::handlers::xiu::NOT_INDEXED,
            "{case}"
        );
        assert_eq!(answer["imports"], json!([]), "{case}");
    }
}
