// codechi:test zit
use std::sync::Arc;

use ::repo_state::Vcs;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::tool_support::project::test_project::{file_record, TestProject};
use super::read_explore_file;

#[test]
fn left_out_explore_file_in_a_flat_sparse_folder_is_left_out() {
    let mut record = file_record("outside/b.rs", Language::Rust, 1);
    record.content_hash = ::source_files::hash_content("fn old() {}\n");
    let fixture = TestProject::with_rows("explore-sparse-source", &[], &[], &[record], false);
    fixture.sparse_checkout(
        &[("inside/a.rs", "fn a() {}\n"), ("outside/b.rs", "fn old() {}\n")],
        "inside",
    );
    assert!(!fixture.root().join("outside/b.rs").exists());
    let mut source = FileSourceFixture::contract();
    source.files.push(("outside/b.rs".into(), b"fn a() {}\n".to_vec()));
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    let project = fixture.open().with_file_source(Arc::new(files));
    for path in ["outside/b.rs"] {
        assert!(read_explore_file(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), path).unwrap().is_none(), "{path}");
    }
}

#[test]
fn unknown_explore_file_in_a_flat_folder_is_not_read() {
    let mut record = file_record("a.rs", Language::Rust, 1);
    record.content_hash = ::source_files::hash_content("fn old() {}\n");
    let fixture = TestProject::with_rows("explore-unknown-source", &[], &[], &[record], false);
    fixture.git(&["init", "-q"]);
    std::fs::write(fixture.root().join("a.rs"), "fn changed() {}\n").unwrap();
    let project = fixture.open();
    std::fs::write(fixture.root().join(".git/config"), "[broken\n").unwrap();
    let result = ::shared::git::default_vcs().working_copy_root(fixture.root());
    assert!(matches!(result, Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)), "{result:?}");
    assert!(read_explore_file(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "a.rs").unwrap().is_none());
}

#[test]
fn layered_unknown_explore_file_reads_the_view() {
    let record = file_record("src/a.rs", Language::Rust, 1);
    let base = TestProject::with_rows("explore-view-base", &[], &[], &[record], false);
    let top = ::shared::test_support::TempDir::new("explore-view-top");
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
    assert!(vcs.sparse_leaves_out(&top.path, "src/a.rs").is_err());
    assert!(vcs.revision(&top.path).is_ok());
    let snapshot = read_explore_file(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), &top.path), "src/a.rs").unwrap().unwrap();
    assert_eq!(snapshot.text, "fn alpha() {}\n");
    assert!(!snapshot.stale);
}

#[test]
fn layered_left_out_explore_file_reads_the_view_not_a_stray_file() {
    let record = file_record("outside/b.rs", Language::Rust, 1);
    let base = TestProject::with_rows("explore-left-base", &[], &[], &[record], false);
    let top = ::shared::test_support::TempDir::new("explore-left-top");
    for (path, text) in [("outside/b.rs", "fn alpha() {}\n"), ("inside/a.rs", "fn inside() {}\n")] {
        let file = top.path.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    for args in [
        &["init", "-q"][..],
        &["add", "outside/b.rs", "inside/a.rs"],
        &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture"],
        &["sparse-checkout", "set", "inside"],
    ] {
        let output = std::process::Command::new("git").current_dir(&top.path).env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null").args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    }
    assert!(!top.path.join("outside/b.rs").exists());
    std::fs::create_dir_all(top.path.join("outside")).unwrap();
    std::fs::write(top.path.join("outside/b.rs"), "fn disk_only() {}\n").unwrap();
    let layer = ::store::LayeredStore::create(
        &::store::location::database_path(&top.path),
        Box::new(::store::Store::open_reader(&::store::location::database_path(base.root())).unwrap()),
    ).unwrap();
    drop(layer);
    let project = ::tool_support::project::IndexedProject::open_overlay(&top.path, &[base.root().to_path_buf()]).unwrap();
    assert!(matches!(::shared::git::default_vcs().sparse_leaves_out(&top.path, "outside/b.rs"), Ok(true)));
    let snapshot = read_explore_file(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), &top.path), "outside/b.rs").unwrap().unwrap();
    assert_eq!(snapshot.text, "fn alpha() {}\n");
    assert!(!snapshot.stale);
}

#[test]
fn unknown_explore_file_in_a_layered_folder_with_failed_top_is_not_read() {
    let record = file_record("a.rs", Language::Rust, 1);
    let base = TestProject::with_rows("explore-unknown-base", &[], &[], &[record], false);
    let top = ::shared::test_support::TempDir::new("explore-unknown-top");
    let output = std::process::Command::new("git").current_dir(&top.path).args(["init", "-q"]).output().unwrap();
    assert!(output.status.success());
    std::fs::write(top.path.join("a.rs"), "fn disk() {}\n").unwrap();
    let layer = ::store::LayeredStore::create(
        &::store::location::database_path(&top.path),
        Box::new(::store::Store::open_reader(&::store::location::database_path(base.root())).unwrap()),
    ).unwrap();
    drop(layer);
    let project = ::tool_support::project::IndexedProject::open_overlay(&top.path, &[base.root().to_path_buf()]).unwrap();
    std::fs::write(top.path.join(".git/config"), "[broken\n").unwrap();
    assert!(matches!(::shared::git::default_vcs().working_copy_root(&top.path), Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)));
    assert!(read_explore_file(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), &top.path), "a.rs").unwrap().is_none());
}
