use super::*;

pub(super) fn rit_tools_status_changes_render_the_added_modified_and_removed_counts_of_a_real_repo() {
    let repo = IndexedRepo::new(
        "status-changes-counts",
        &[
            ("src/keep.rs", "pub fn keep() {}\n"),
            ("src/edit.rs", "pub fn edit() {}\n"),
            ("src/gone_a.rs", "pub fn gone_a() {}\n"),
            ("src/gone_b.rs", "pub fn gone_b() {}\n"),
            ("src/gone_c.rs", "pub fn gone_c() {}\n"),
        ],
    );
    write(repo.root(), "src/edit.rs", "pub fn edit() {}\npub fn edit_again() {}\n");
    write(repo.root(), "src/new_a.rs", "pub fn new_a() {}\n");
    write(repo.root(), "src/new_b.rs", "pub fn new_b() {}\n");
    for gone in ["src/gone_a.rs", "src/gone_b.rs", "src/gone_c.rs"] {
        std::fs::remove_file(repo.root().join(gone)).unwrap();
    }
    let text = status_counted_text(&repo);
    assert!(text.contains("\n**Changes since index:** 2 added, 1 modified, 3 removed\n"), "{text}");
}

pub(super) fn rit_tools_status_changes_an_unchanged_indexed_repo_renders_zero_counts() {
    let repo = IndexedRepo::new(
        "status-changes-unchanged",
        &[("src/keep.rs", "pub fn keep() {}\n"), ("src/other.rs", "pub fn other() {}\n")],
    );
    let text = status_counted_text(&repo);
    assert!(text.contains("\n**Changes since index:** 0 added, 0 modified, 0 removed\n"), "{text}");
}

pub(super) fn rit_tools_status_changes_an_empty_index_with_no_files_on_disk_measures_zero() {
    let repo = IndexedRepo::new("status-changes-empty", &[]);
    let text = status_counted_text(&repo);
    assert!(text.contains("\n**Files indexed:** 0\n"), "{text}");
    assert!(text.contains("\n**Changes since index:** 0 added, 0 modified, 0 removed\n"), "{text}");
}
