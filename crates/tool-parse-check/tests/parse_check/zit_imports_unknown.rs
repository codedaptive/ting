// codechi:test zit
use ::repo_state::Vcs;
use ::shared::Language;
use ::tool_parse_check::handlers::xiu_imports::answer_imports;
use ::tool_support::checkpoint::{BudgetedSync, FreshBudget};
use ::tool_support::project::test_project::{file_record, TestProject};
use serde_json::{json, Value};

use crate::xiu_c_fixture::{json_answer, RecordingFreshSync};

#[test]
fn answer_imports_layered_unknown_membership_reads_view() {
    let mut record = file_record("src/a.rs", Language::Rust, 1);
    record.content_hash = "ebcc5720021bf47bfabe96dad76adc138591fdc7f63abc0ecf37614396639ca7".into();
    let base = TestProject::with_rows("imports-view-unknown", &[], &[], &[record], false);
    let top = ::shared::test_support::TempDir::new("imports-view-top");
    std::fs::create_dir_all(top.path.join("src")).unwrap();
    std::fs::create_dir_all(top.path.join("inside")).unwrap();
    std::fs::write(top.path.join("src/a.rs"), "use old::item;\n").unwrap();
    std::fs::write(top.path.join("inside/a.rs"), "fn inside() {}\n").unwrap();
    for args in [
        &["init", "-q"][..],
        &["add", "src/a.rs", "inside/a.rs"],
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
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    std::fs::create_dir_all(top.path.join("src")).unwrap();
    std::fs::write(top.path.join("src/a.rs"), "use disk::other;\n").unwrap();
    let layer = ::store::LayeredStore::create(
        &::store::location::database_path(&top.path),
        Box::new(
            ::store::Store::open_reader(&::store::location::database_path(base.root())).unwrap(),
        ),
    )
    .unwrap();
    drop(layer);
    let project = ::tool_support::project::IndexedProject::open_overlay(
        &top.path,
        &[base.root().to_path_buf()],
    )
    .unwrap();
    let patterns = top.path.join(".git/info/sparse-checkout");
    std::fs::remove_file(&patterns).unwrap();
    std::fs::create_dir(&patterns).unwrap();
    let vcs = ::shared::git::default_vcs();
    assert!(vcs.working_copy_root(&top.path).is_ok());
    assert!(vcs.sparse_leaves_out(&top.path, "src/a.rs").is_err());
    assert!(vcs.revision(&top.path).is_ok());
    let sync = RecordingFreshSync::default();
    let args = json!({"file": "src/a.rs"});
    let answer = json_answer(answer_imports(
        &project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    ));
    assert_eq!(answer["file"], "src/a.rs", "{answer}");
    assert_eq!(
        answer["hash"], "ebcc5720021bf47bfabe96dad76adc138591fdc7f63abc0ecf37614396639ca7",
        "{answer}"
    );
    assert_eq!(answer.get("not_indexed"), None, "{answer}");
    assert_eq!(answer["stale"], false, "{answer}");
    assert_eq!(answer["imports"].as_array().unwrap().len(), 1, "{answer}");
    assert_eq!(answer["imports"][0]["text"], "use old::item;", "{answer}");
    assert!(sync.0.lock().unwrap().is_empty());
}

#[test]
fn answer_imports_layered_unknown_with_failed_top_is_not_read() {
    let record = file_record("a.rs", Language::Rust, 1);
    let base = TestProject::with_rows("imports-unknown-base", &[], &[], &[record], false);
    let top = ::shared::test_support::TempDir::new("imports-unknown-top");
    let output = std::process::Command::new("git")
        .current_dir(&top.path)
        .args(["init", "-q"])
        .output()
        .unwrap();
    assert!(output.status.success());
    std::fs::write(top.path.join("a.rs"), "use disk::item;\n").unwrap();
    let layer = ::store::LayeredStore::create(
        &::store::location::database_path(&top.path),
        Box::new(
            ::store::Store::open_reader(&::store::location::database_path(base.root())).unwrap(),
        ),
    )
    .unwrap();
    drop(layer);
    let project = ::tool_support::project::IndexedProject::open_overlay(
        &top.path,
        &[base.root().to_path_buf()],
    )
    .unwrap();
    std::fs::write(top.path.join(".git/config"), "[broken\n").unwrap();
    assert!(matches!(
        ::shared::git::default_vcs().working_copy_root(&top.path),
        Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)
    ));
    let sync = RecordingFreshSync::default();
    let args = json!({"file": "a.rs"});
    let answer = json_answer(answer_imports(
        &project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    ));
    assert_eq!(answer["file"], "a.rs", "{answer}");
    assert_eq!(answer.get("hash"), Some(&Value::Null), "{answer}");
    assert_eq!(
        answer["not_indexed"],
        "not read: version control did not answer whether the sparse folder holds this path",
        "{answer}"
    );
    assert_eq!(answer["imports"], json!([]), "{answer}");
    assert!(sync.0.lock().unwrap().is_empty());
}

#[test]
fn answer_imports_does_not_read_a_recorded_unknown_path() {
    let mut record = file_record("a.rs", Language::Rust, 1);
    record.content_hash = ::source_files::hash_content("use old::item;\n");
    let fixture = TestProject::with_rows("imports-unknown", &[], &[], &[record], false);
    fixture.git(&["init", "-q"]);
    std::fs::write(fixture.root().join("a.rs"), "use changed::item;\n").unwrap();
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
    let sync = RecordingFreshSync::default();
    let args = json!({"file": "a.rs"});
    let answer = json_answer(answer_imports(
        &project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    ));
    assert_eq!(answer.get("hash"), Some(&Value::Null), "{answer}");
    assert_eq!(
        answer["not_indexed"],
        "not read: version control did not answer whether the sparse folder holds this path",
        "{answer}"
    );
    assert_eq!(answer["imports"], json!([]), "{answer}");
    assert!(sync.0.lock().unwrap().is_empty());
}
