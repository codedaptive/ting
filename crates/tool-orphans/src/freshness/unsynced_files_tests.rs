// codechi:test rit
use crate::freshness::unsynced_files;
use tool_support::queries_shared::{ChangedFile, ChangeStatus};

fn file(path: &str, status: ChangeStatus) -> ChangedFile {
    ChangedFile { path: path.into(), status, old_path: None, ranges: vec![], hunks: vec![], ranges_unread: false }
}

fn run(files: &[ChangedFile]) -> Vec<String> {
    unsynced_files(files,
        &|path| if path == "unindexed" { None } else { Some("stored".into()) },
        &|path| path != "missing",
        &|path| match path { "unreadable" => None, "equal" => Some("stored".into()), _ => Some("changed".into()) },
    )
}

#[test]
fn deleted_file_is_skipped_even_if_hash_differs() {
    assert!(run(&[file("deleted", ChangeStatus::Deleted)]).is_empty());
}

#[test]
fn outside_root_is_skipped_even_if_hash_differs() {
    assert!(run(&[file("../outside", ChangeStatus::Modified), file("/absolute", ChangeStatus::Added)]).is_empty());
}

#[test]
fn file_without_stored_hash_is_skipped() {
    assert!(run(&[file("unindexed", ChangeStatus::Added)]).is_empty());
}

#[test]
fn missing_file_is_skipped() {
    assert!(run(&[file("missing", ChangeStatus::Modified)]).is_empty());
}

#[test]
fn unreadable_file_is_skipped() {
    assert!(run(&[file("unreadable", ChangeStatus::Modified)]).is_empty());
}

#[test]
fn equal_hash_is_skipped() {
    assert!(run(&[file("equal", ChangeStatus::Modified)]).is_empty());
}

#[test]
fn differing_hashes_are_listed_in_diff_order() {
    let files = [file("z.rs", ChangeStatus::Modified), file("equal", ChangeStatus::Modified), file("a.rs", ChangeStatus::Renamed), file("new.rs", ChangeStatus::Added)];
    assert_eq!(run(&files), vec!["z.rs", "a.rs", "new.rs"]);
}
