//! Appending a burn-down row preserves existing content and starts a new table when the latest header is old
//! or absent; subsequent rows use the current table without repeating its header.
use crate::append_burndown::append_burndown;
use crate::test_dir::TestDir;

const HEADER: &str = "| date | commit | matched | judged | reported | status | files | search | callers | callees | impact | node | unresolved |\n\
                      |---|---|---|---|---|---|---|---|---|---|---|---|---|\n";
const ROW1: &str = "| 2026-11-04 | 7e5457a | matched 8/27 | judged 13 | reported 0 | status 0/1 | files 0/0 | search 3/4 | callers 1/3 | callees 0/0 | impact 3/3 | node 2/6 | unresolved 4 |\n";
const ROW2: &str = "| 2026-11-05 | 8f6a0b1 | matched 18/25 | judged 3 | reported 4 | status 0/1 | files 0/5 | search 1/4 | callers 0/3 | callees 0/2 | impact 1/3 | node 0/6 | unresolved 1 |\n";
const OLD_TABLE: &str = "| date | commit | matched | status | files | search | callers | callees | impact | node | unresolved |\n\
                         |---|---|---|---|---|---|---|---|---|---|---|\n\
                         | 2026-11-20 | 84c5b12f | matched 18/25 | status 0/1 | files 0/5 | search 1/4 | callers 0/3 | callees 0/2 | impact 1/3 | node 0/6 | unresolved 1 |\n";

fn append_burndown_to_a_new_file_writes_the_header_then_the_row() {
    let dir = TestDir::new("burndown-new");
    append_burndown(&dir.path.join("burndown.md"), ROW1).unwrap();
    assert_eq!(dir.read("burndown.md"), format!("{HEADER}{ROW1}"));
}

fn append_burndown_to_an_empty_file_writes_the_header_then_the_row() {
    let dir = TestDir::new("burndown-empty");
    dir.write("burndown.md", "");
    append_burndown(&dir.path.join("burndown.md"), ROW1).unwrap();
    assert_eq!(dir.read("burndown.md"), format!("{HEADER}{ROW1}"));
}

fn append_burndown_to_a_table_appends_the_row_alone() {
    let dir = TestDir::new("burndown-more");
    let file = dir.path.join("burndown.md");
    append_burndown(&file, ROW1).unwrap();
    append_burndown(&file, ROW2).unwrap();
    assert_eq!(dir.read("burndown.md"), format!("{HEADER}{ROW1}{ROW2}"));
}

fn append_burndown_after_an_old_header_preserves_the_old_table_and_starts_a_new_one() {
    let dir = TestDir::new("burndown-old-header");
    dir.write("burndown.md", OLD_TABLE);
    append_burndown(&dir.path.join("burndown.md"), ROW1).unwrap();
    assert_eq!(dir.read("burndown.md"), format!("{OLD_TABLE}\n{HEADER}{ROW1}"));
}

fn append_burndown_after_content_without_a_header_starts_a_new_table() {
    let dir = TestDir::new("burndown-no-header");
    dir.write("burndown.md", "Existing notes.\n");
    append_burndown(&dir.path.join("burndown.md"), ROW1).unwrap();
    assert_eq!(dir.read("burndown.md"), format!("Existing notes.\n\n{HEADER}{ROW1}"));
}

fn append_burndown_after_old_content_without_a_final_newline_adds_one() {
    let dir = TestDir::new("burndown-no-newline");
    dir.write("burndown.md", "| date | old header |\n| old row |");
    append_burndown(&dir.path.join("burndown.md"), ROW1).unwrap();
    assert_eq!(
        dir.read("burndown.md"),
        format!("| date | old header |\n| old row |\n\n{HEADER}{ROW1}")
    );
}

fn append_burndown_after_switching_from_an_old_table_adds_only_the_next_row() {
    let dir = TestDir::new("burndown-switched");
    dir.write("burndown.md", OLD_TABLE);
    let file = dir.path.join("burndown.md");
    append_burndown(&file, ROW1).unwrap();
    append_burndown(&file, ROW2).unwrap();
    assert_eq!(dir.read("burndown.md"), format!("{OLD_TABLE}\n{HEADER}{ROW1}{ROW2}"));
}

fn append_burndown_uses_the_last_header_even_if_an_earlier_header_is_current() {
    let dir = TestDir::new("burndown-last-header");
    dir.write("burndown.md", &format!("{HEADER}{ROW1}\n{OLD_TABLE}"));
    append_burndown(&dir.path.join("burndown.md"), ROW2).unwrap();
    assert_eq!(
        dir.read("burndown.md"),
        format!("{HEADER}{ROW1}\n{OLD_TABLE}\n{HEADER}{ROW2}")
    );
}

case_table! {
    append_burndown_to_a_new_file_writes_the_header_then_the_row,
    append_burndown_to_an_empty_file_writes_the_header_then_the_row,
    append_burndown_to_a_table_appends_the_row_alone,
    append_burndown_after_an_old_header_preserves_the_old_table_and_starts_a_new_one,
    append_burndown_after_content_without_a_header_starts_a_new_table,
    append_burndown_after_old_content_without_a_final_newline_adds_one,
    append_burndown_after_switching_from_an_old_table_adds_only_the_next_row,
    append_burndown_uses_the_last_header_even_if_an_earlier_header_is_current,
}
