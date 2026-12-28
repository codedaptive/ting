// codechi:test zit
use std::sync::Arc;

use ::repo_state::Vcs;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::source_files::hash_content;
use ::tool_support::handlers::xiu::files_json;
use ::tool_support::project::test_project::{file_record, TestProject};
use serde_json::json;

#[test]
fn files_json_does_not_read_when_vcs_membership_is_unknown() {
    let mut record = file_record("a.rs", Language::Rust, 1);
    record.content_hash = hash_content("fn old() {}\n");
    let fixture = TestProject::with_rows("files-json-unknown", &[], &[], &[record], false);
    fixture.git(&["init", "-q"]);
    std::fs::write(fixture.root().join("a.rs"), "fn changed() {}\n").unwrap();
    let project = fixture.open();
    std::fs::write(fixture.root().join(".git/config"), "[broken\n").unwrap();
    let result = ::shared::git::default_vcs().working_copy_root(fixture.root());
    assert!(matches!(result, Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)), "{result:?}");
    for (path, expected) in [("a.rs", json!([{"file": "a.rs", "hash": null, "stale": false}]))] {
        assert_eq!(files_json(&project, &[path]), expected, "{path}");
    }
}

#[test]
fn files_json_leaves_a_left_out_path_out_of_a_flat_sparse_folder() {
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
    for (path, hash, stale) in [("outside/b.rs", serde_json::Value::Null, false)] {
        assert_eq!(files_json(&project, &[path]), json!([{"file": path, "hash": hash, "stale": stale}]));
    }
}
