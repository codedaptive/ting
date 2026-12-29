// codechi:test zit
use ::repo_state::Vcs;
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{
    DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, Language,
    UnnamedEntry,
};
use ::tool_parse_check::handlers::xiu_module_path::answer_module_path;
use ::tool_support::checkpoint::{BudgetedSync, FreshBudget};
use ::tool_support::project::test_project::{file_record, TestProject};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct RefusingSource {
    inner: MemoryFileSource,
    refused: Option<PathBuf>,
}

impl FileSource for RefusingSource {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        self.inner.read_files(requests, limit)
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        self.inner.list_directory(path)
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        self.inner.unnamed_paths(path)
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.inner.is_dir(path)
    }

    fn dir_state(&self, path: &Path) -> DirState {
        self.inner.dir_state(path)
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.inner.canonicalize(path)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        if self.refused.as_deref() == Some(path) {
            Err(FileSourceError::Io("permission denied".into()))
        } else {
            self.inner.metadata(path)
        }
    }

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.inner.symlink_metadata(path)
    }

    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.inner.read_link(path)
    }
}

struct CountingSync(AtomicUsize);

impl FreshSync for CountingSync {
    fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(0)
    }
}

#[test]
fn answer_module_path_reports_refused_target_and_owner_as_unread() {
    let target = "src/net/http.rs";
    let contents = [
        ("Cargo.toml", "[package]\nname = \"my-app\"\n"),
        ("src/lib.rs", "pub mod net;\n"),
        ("src/net.rs", "pub mod http;\n"),
        (target, "pub fn request() {}\n"),
    ];
    let records: Vec<_> = contents[1..2]
        .iter()
        .map(|(path, text)| {
            let mut record = file_record(path, Language::Rust, 1);
            record.content_hash = ::source_files::hash_content(text);
            record
        })
        .collect();
    let fixture = TestProject::with_rows("module-path-refused", &[], &[], &records, false);
    let mut source = FileSourceFixture::contract();
    source.files = contents
        .iter()
        .map(|(path, text)| ((*path).into(), text.as_bytes().to_vec()))
        .collect();
    let mut answers = Vec::new();
    for refused in [Some(target), Some("src/net.rs"), None] {
        let files = RefusingSource {
            inner: MemoryFileSource::from_fixture(fixture.root(), &source, None, false),
            refused: refused.map(|path| fixture.root().join(path)),
        };
        let project = fixture.open().with_file_source(Arc::new(files));
        let sync = CountingSync(AtomicUsize::new(0));
        let args = json!({"file": target, "language": "rust"});
        let response = answer_module_path(
            &project,
            args.as_object().unwrap(),
            Some(BudgetedSync {
                sync: &sync,
                budget: FreshBudget::start(30_000),
            }),
        );
        let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
        answers.push((refused, answer, sync.0.load(Ordering::SeqCst)));
    }
    for (refused, answer, syncs) in answers {
        assert_eq!(answer["file"], target, "{refused:?}: {answer}");
        assert_eq!(answer["language"], "rust", "{refused:?}: {answer}");
        if refused.is_some() {
            assert_eq!(syncs, usize::from(refused == Some("src/net.rs")), "{refused:?}: {answer}");
            assert_eq!(answer.get("hash"), Some(&Value::Null), "{refused:?}: {answer}");
            assert_eq!(answer.get("module_path"), Some(&Value::Null), "{refused:?}: {answer}");
            assert_eq!(answer["not_indexed"], ::tool_support::handlers::xiu::NOT_READ, "{refused:?}: {answer}");
            assert_eq!(answer.get("not_found"), None, "{refused:?}: {answer}");
            assert_eq!(answer.get("files"), None, "{refused:?}: {answer}");
        } else {
            assert_eq!(answer["module_path"], "crate::net::http", "{answer}");
        }
    }
}

#[test]
fn answer_module_path_does_not_sync_left_out_files() {
    let mut record = file_record("outside/b.rs", Language::Rust, 1);
    record.content_hash = ::source_files::hash_content("fn old() {}\n");
    let fixture = TestProject::with_rows("module-path-sparse", &[], &[], &[record], false);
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
    source
        .files
        .push(("inside/a.rs".into(), b"fn a() {}\n".to_vec()));
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    let project = fixture.open().with_file_source(Arc::new(files));
    for (path, expected_syncs) in [("outside/b.rs", 0), ("inside/a.rs", 1)] {
        let sync = CountingSync(AtomicUsize::new(0));
        let args = json!({"file": path, "language": "rust"});
        answer_module_path(
            &project,
            args.as_object().unwrap(),
            Some(BudgetedSync {
                sync: &sync,
                budget: FreshBudget::start(30_000),
            }),
        );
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
    source
        .files
        .push(("outside/c.rs".into(), b"fn c() {}\n".to_vec()));
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    let project = fixture.open().with_file_source(Arc::new(files));
    for (path, expected_syncs) in [("outside/c.rs", 0)] {
        let sync = CountingSync(AtomicUsize::new(0));
        let args = json!({"file": path, "language": "rust"});
        answer_module_path(
            &project,
            args.as_object().unwrap(),
            Some(BudgetedSync {
                sync: &sync,
                budget: FreshBudget::start(30_000),
            }),
        );
        assert_eq!(sync.0.load(Ordering::SeqCst), expected_syncs, "{path}");
    }
}

#[test]
fn answer_module_path_leaves_the_path_out_in_a_flat_sparse_folder() {
    let mut record = file_record("outside/b.rs", Language::Rust, 1);
    record.content_hash = ::source_files::hash_content("fn old() {}\n");
    let fixture = TestProject::with_rows("module-path-flat-sparse", &[], &[], &[record], false);
    fixture.sparse_checkout(
        &[
            ("inside/a.rs", "fn a() {}\n"),
            ("outside/b.rs", "fn old() {}\n"),
        ],
        "inside",
    );
    assert!(!fixture.root().join("outside/b.rs").exists());
    let mut source = FileSourceFixture::contract();
    source
        .files
        .push(("outside/b.rs".into(), b"fn old() {}\n".to_vec()));
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    let present = fixture.open().with_file_source(Arc::new(files));
    for (case, project) in [("present", present), ("absent", fixture.open())] {
        let sync = CountingSync(AtomicUsize::new(0));
        let args = json!({"file": "outside/b.rs", "language": "rust"});
        let response = answer_module_path(
            &project,
            args.as_object().unwrap(),
            Some(BudgetedSync {
                sync: &sync,
                budget: FreshBudget::start(30_000),
            }),
        );
        let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
        assert_eq!(sync.0.load(Ordering::SeqCst), 0, "{case}: {answer}");
        assert_eq!(answer["file"], "outside/b.rs", "{case}: {answer}");
        assert_eq!(answer.get("hash"), Some(&Value::Null), "{case}: {answer}");
        assert_eq!(answer["module_path"], Value::Null, "{case}: {answer}");
        assert_eq!(
            answer["not_indexed"],
            ::tool_support::handlers::xiu::NOT_INDEXED,
            "{case}: {answer}"
        );
        assert_eq!(answer.get("not_found"), None, "{case}: {answer}");
        assert_eq!(answer.get("files"), None, "{case}: {answer}");
    }
}

#[test]
fn answer_module_path_does_not_read_an_unknown_flat_path() {
    let mut record = file_record("a.rs", Language::Rust, 1);
    record.content_hash = ::source_files::hash_content("fn old() {}\n");
    let fixture = TestProject::with_rows("module-path-unknown", &[], &[], &[record], false);
    fixture.git(&["init", "-q"]);
    std::fs::write(fixture.root().join("a.rs"), "fn changed() {}\n").unwrap();
    let project = fixture.open();
    std::fs::write(fixture.root().join(".git/config"), "[broken\n").unwrap();
    let result = ::shared::git::default_vcs().working_copy_root(fixture.root());
    assert!(
        matches!(
            result,
            Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)
        ),
        "{result:?}"
    );
    let sync = CountingSync(AtomicUsize::new(0));
    let args = json!({"file": "a.rs", "language": "rust"});
    let response = answer_module_path(
        &project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    );
    let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
    assert_eq!(answer["module_path"], Value::Null, "{answer}");
    assert_eq!(answer["hash"], Value::Null, "{answer}");
    assert_eq!(
        answer["not_indexed"],
        "not read: version control did not answer whether the sparse folder holds this path",
        "{answer}"
    );
    assert_eq!(sync.0.load(Ordering::SeqCst), 0, "{answer}");
}

#[test]
fn answer_module_path_answers_left_out_from_the_view_and_unknown_as_null_in_a_layered_sparse_folder(
) {
    for (case, path, language, stray, unknown, membership_error) in [
        ("absent", "outside/b.py", "python", false, false, false),
        ("stray file", "outside/b.py", "python", true, false, false),
        (
            "unknown membership",
            "outside/b.py",
            "python",
            true,
            true,
            false,
        ),
        (
            "unknown rust absent",
            "src/lib.rs",
            "rust",
            false,
            true,
            false,
        ),
        (
            "unknown rust stray file",
            "src/lib.rs",
            "rust",
            true,
            true,
            false,
        ),
        (
            "unknown membership view succeeds",
            "outside/b.py",
            "python",
            true,
            false,
            true,
        ),
    ] {
        let base = TestProject::with_rows(
            "module-path-layered-sparse",
            &[],
            &[],
            &[
                file_record("inside/a.rs", Language::Rust, 1),
                file_record("outside/b.py", Language::Python, 1),
                file_record("src/lib.rs", Language::Rust, 1),
            ],
            true,
        );
        let top = ::shared::test_support::TempDir::new("module-path-layered-sparse-top");
        for (path, content) in [
            (
                "Cargo.toml",
                "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
            ),
            ("inside/a.rs", "pub fn alpha() {}\n"),
            ("outside/b.py", "pub fn beta() {}\n"),
            ("src/lib.rs", "pub fn original() {}\n"),
        ] {
            let file = top.path.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, content).unwrap();
        }
        for args in [
            &["init", "-q"][..],
            &[
                "add",
                "Cargo.toml",
                "inside/a.rs",
                "outside/b.py",
                "src/lib.rs",
            ],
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
                .current_dir(&top.path)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .args(args)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{case}: {args:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        assert!(!top.path.join(path).exists(), "{case}");
        if stray {
            std::fs::create_dir_all(top.path.join(path).parent().unwrap()).unwrap();
            std::fs::write(top.path.join(path), "pub fn stray() {}\n").unwrap();
        }
        let layer = ::store::LayeredStore::create(
            &::store::location::database_path(&top.path),
            Box::new(
                ::store::Store::open_reader(&::store::location::database_path(base.root()))
                    .unwrap(),
            ),
        )
        .unwrap();
        drop(layer);
        let project = ::tool_support::project::IndexedProject::open_overlay(
            &top.path,
            &[base.root().to_path_buf()],
        )
        .unwrap();
        if unknown {
            std::fs::write(top.path.join(".git/config"), "[broken\n").unwrap();
            let result = ::shared::git::default_vcs().working_copy_root(&top.path);
            assert!(
                matches!(
                    result,
                    Err(::repo_state::VcsError::Failed(_))
                        | Err(::repo_state::VcsError::Unavailable)
                ),
                "{result:?}"
            );
        }
        if membership_error {
            let patterns = top.path.join(".git/info/sparse-checkout");
            std::fs::remove_file(&patterns).unwrap();
            std::fs::create_dir(&patterns).unwrap();
            let vcs = ::shared::git::default_vcs();
            assert!(vcs.working_copy_root(&top.path).is_ok(), "{case}");
            assert!(vcs.sparse_leaves_out(&top.path, path).is_err(), "{case}");
            assert!(vcs.revision(&top.path).is_ok(), "{case}");
        }
        let sync = CountingSync(AtomicUsize::new(0));
        let args = json!({"file": path, "language": language});
        let response = answer_module_path(
            &project,
            args.as_object().unwrap(),
            Some(BudgetedSync {
                sync: &sync,
                budget: FreshBudget::start(30_000),
            }),
        );
        let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
        assert_eq!(sync.0.load(Ordering::SeqCst), 0, "{case}: {answer}");
        assert_eq!(answer["file"], path, "{case}: {answer}");
        if unknown {
            assert_eq!(
                answer.get("module_path"),
                Some(&Value::Null),
                "{case}: {answer}"
            );
            assert_eq!(answer.get("hash"), Some(&Value::Null), "{case}: {answer}");
            assert_eq!(answer["not_indexed"], "not read: version control did not answer whether the sparse folder holds this path", "{case}: {answer}");
        } else {
            assert_eq!(answer["module_path"], "outside.b", "{case}: {answer}");
            assert_eq!(
                answer["hash"], "7fbc8b1da7ba5b76ce27687627410e05cf61140493eb33b54e588caf5430e80e",
                "{case}: {answer}"
            );
            assert_eq!(
                answer["files"][0]["hash"], answer["hash"],
                "{case}: {answer}"
            );
            assert_eq!(answer.get("not_indexed"), None, "{case}: {answer}");
        }
    }
}
