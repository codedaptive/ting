use std::time::{Duration, UNIX_EPOCH};

use ::source_files_content::hash_content;
use ::shared::FileRecord;
use ::shared::Language;
use ::tool_support::project::test_project::file_record;
use ::tool_support::project::test_project::TestProject;

use ::tool_node::handlers::node::is_file_stale_on_disk;

const INDEXED: &str = "fn a() {}\n";

/// A project whose record of `src/a.rs` has `INDEXED`'s hash, `size` and `modified_at`, with `now` on disk at
/// mtime 5,000 ms.
fn project(label: &str, size: u64, modified_at: i64, now: &str) -> TestProject {
    let record = FileRecord {
        content_hash: hash_content(INDEXED),
        size,
        modified_at,
        ..file_record("src/a.rs", Language::Rust, 0)
    };
    let project = TestProject::with_rows(label, &[], &[], &[record], false);
    let path = project.root().join("src/a.rs");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, now).unwrap();
    let file = std::fs::File::options().write(true).open(&path).unwrap();
    file.set_modified(UNIX_EPOCH + Duration::from_millis(5_000))
        .unwrap();
    project
}

fn rit_the_same_size_and_mtime_with_other_content_is_stale() {
    let project = project("stale-stat", 10, 5_000, "fn z() {}\n");
    assert!(is_file_stale_on_disk(&project.open(), "src/a.rs"));
}

fn rit_a_new_stat_is_stale_only_when_the_content_changed() {
    let changed = project("stale-changed", 1, 1, "fn b() {}\nfn c() {}\n");
    assert!(is_file_stale_on_disk(&changed.open(), "src/a.rs"));
    let rewritten = project("stale-rewritten", 1, 1, INDEXED);
    assert!(!is_file_stale_on_disk(&rewritten.open(), "src/a.rs"));
}

fn rit_no_record_is_not_stale_but_recorded_gone_file_is_stale() {
    let project = project("stale-none", 1, 1, "fn b() {}\n");
    std::fs::remove_file(project.root().join("src/a.rs")).unwrap();
    for (path, expected) in [("src/b.rs", false), ("src/a.rs", true)] {
        assert_eq!(is_file_stale_on_disk(&project.open(), path), expected, "{path}");
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_the_same_size_and_mtime_with_other_content_is_stale,
        rit_a_new_stat_is_stale_only_when_the_content_changed,
        rit_no_record_is_not_stale_but_recorded_gone_file_is_stale,
    );
}
