// codechi:test zit
use std::path::Path;

use super::stale_files_with;
use crate::project::test_project::file_record;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::source_files::hash_content;

#[test]
fn stale_records_are_selected_using_the_supplied_source() {
    let root = Path::new("/stale-files-test");
    let mut fixture = FileSourceFixture::contract();
    fixture.files.extend([
        ("same.rs".into(), b"fn a() {}".to_vec()),
        ("changed.rs".into(), b"fn b() {}".to_vec()),
    ]);
    let files = MemoryFileSource::from_fixture(root, &fixture, None, false);
    let records: Vec<_> = ["same.rs", "changed.rs", "missing.rs"]
        .into_iter()
        .map(|path| {
            let mut record = file_record(path, Language::Rust, 1);
            record.content_hash = hash_content("fn a() {}");
            record
        })
        .collect();
    assert_eq!(
        stale_files_with(&files, root, &records),
        vec!["changed.rs", "missing.rs"]
    );
}

#[test]
fn present_left_out_file_is_never_stale_and_starts_no_sync() {
    use crate::checkpoint::{BudgetedSync, FreshBudget};
    use crate::handlers::read_caught_up_tests::RecordingSync;
    use crate::handlers::{read_caught_up, OneStateAnswer};
    use crate::project::test_project::TestProject;
    use std::sync::Mutex;

    let mut record = file_record("outside/b.rs", Language::Rust, 1);
    record.content_hash = hash_content("fn a() {}\n");
    let fixture = TestProject::with_rows(
        "stale-files-present-left-out",
        &[],
        &[],
        std::slice::from_ref(&record),
        false,
    );
    fixture.sparse_checkout(
        &[
            ("inside/a.rs", "fn a() {}\n"),
            ("outside/b.rs", "fn old() {}\n"),
            ("outside/c.rs", "fn c() {}\n"),
        ],
        "inside",
    );
    fixture.git(&["update-index", "--no-skip-worktree", "outside/b.rs"]);
    std::fs::create_dir_all(fixture.root().join("outside")).unwrap();
    std::fs::write(fixture.root().join("outside/b.rs"), "fn old() {}\n").unwrap();
    let project = fixture.open();
    assert_eq!(
        stale_files_with(
            project.file_source(),
            fixture.root(),
            std::slice::from_ref(&record)
        ),
        Vec::<String>::new()
    );
    let sync = RecordingSync {
        syncs: Mutex::new(0),
        catches_up: false,
    };
    let read = read_caught_up(
        &project,
        false,
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
        |_| OneStateAnswer::Answer {
            body: String::new(),
            tail: String::new(),
            completeness: None,
            used: vec![record.clone()],
        },
    );
    assert!(read.is_ok_and(|(_, stale, _)| stale.is_empty()));
    assert_eq!(*sync.syncs.lock().unwrap(), 0);
}
