// codechi:test zit
use super::*;
use ::repo_state::Vcs;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use std::sync::Arc;
use ::tool_support::project::test_project::{file_record, TestProject};

#[test]
fn explore_file_exists_excludes_left_out_paths_in_a_flat_sparse_folder() {
    let fixture = TestProject::with_rows("explore-exists-sparse", &[], &[], &[], false);
    fixture.sparse_checkout(
        &[("inside/a.rs", "fn a() {}\n"), ("outside/b.rs", "fn old() {}\n")],
        "inside",
    );
    assert!(!fixture.root().join("outside/b.rs").exists());
    let mut source = FileSourceFixture::contract();
    source.files.extend([
        ("outside/b.rs".into(), b"fn memory() {}\n".to_vec()),
        ("inside/a.rs".into(), b"fn a() {}\n".to_vec()),
    ]);
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    let project = fixture.open().with_file_source(Arc::new(files));
    for (path, expected) in [("outside/b.rs", false), ("inside/a.rs", true)] {
        assert_eq!(explore_file_exists(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), path).unwrap(), expected, "{path}");
    }
}

#[test]
fn layered_unknown_explore_file_exists_uses_the_view() {
    let record = file_record("src/a.rs", ::shared::Language::Rust, 1);
    let base = TestProject::with_rows("exists-view-base", &[], &[], &[record], false);
    let top = ::shared::test_support::TempDir::new("exists-view-top");
    std::fs::create_dir_all(top.path.join("src")).unwrap();
    std::fs::create_dir_all(top.path.join("inside")).unwrap();
    std::fs::write(top.path.join("src/a.rs"), "fn alpha() {}\n").unwrap();
    std::fs::write(top.path.join("inside/a.rs"), "fn inside() {}\n").unwrap();
    for args in [
        &["init", "-q"][..],
        &["add", "src/a.rs", "inside/a.rs"],
        &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture"],
        &["sparse-checkout", "set", "inside"],
    ] {
        let output = std::process::Command::new("git").current_dir(&top.path).env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null").args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    }
    std::fs::create_dir_all(top.path.join("src")).unwrap();
    std::fs::write(top.path.join("src/a.rs"), "fn disk_only() {}\n").unwrap();
    std::fs::write(top.path.join("src/uncommitted.rs"), "fn uncommitted() {}\n").unwrap();
    let layer = ::store::LayeredStore::create(
        &::store::location::database_path(&top.path),
        Box::new(::store::Store::open_reader(&::store::location::database_path(base.root())).unwrap()),
    ).unwrap();
    drop(layer);
    let project = ::tool_support::project::IndexedProject::open_overlay(&top.path, &[base.root().to_path_buf()]).unwrap();
    let patterns = top.path.join(".git/info/sparse-checkout");
    std::fs::remove_file(&patterns).unwrap();
    std::fs::create_dir(&patterns).unwrap();
    let vcs = ::shared::git::default_vcs();
    assert!(vcs.working_copy_root(&top.path).is_ok());
    for path in ["src/a.rs", "src/uncommitted.rs"] {
        assert!(vcs.sparse_leaves_out(&top.path, path).is_err());
    }
    assert!(vcs.revision(&top.path).is_ok());
    for (path, expected) in [("src/a.rs", true), ("src/uncommitted.rs", false)] {
        assert_eq!(explore_file_exists(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), &top.path), path).unwrap(), expected, "{path}");
    }
}

#[test]
fn explore_file_exists_excludes_a_recorded_unknown_path() {
    let record = file_record("a.rs", ::shared::Language::Rust, 1);
    let fixture = TestProject::with_rows("explore-exists-unknown", &[], &[], &[record], false);
    fixture.git(&["init", "-q"]);
    std::fs::write(fixture.root().join("a.rs"), "fn changed() {}\n").unwrap();
    let project = fixture.open();
    std::fs::write(fixture.root().join(".git/config"), "[broken\n").unwrap();
    let result = ::shared::git::default_vcs().working_copy_root(fixture.root());
    assert!(matches!(result, Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)), "{result:?}");
    assert!(!explore_file_exists(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "a.rs").unwrap());
}
