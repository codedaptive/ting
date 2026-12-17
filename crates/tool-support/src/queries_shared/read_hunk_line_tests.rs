// codechi:test zit
use super::hunk_cursor::HunkCursor;
use super::read_hunk_line::read_hunk_line;

fn open(old_left: u32, new_left: u32, next: u32) -> HunkCursor {
    HunkCursor {
        old_left,
        new_left,
        next,
        ..HunkCursor::default()
    }
}

#[test]
fn context_line_spends_one_line_of_each_image() {
    let mut cur = open(2, 2, 10);
    read_hunk_line(&mut cur, None, " same");
    assert_eq!(cur, open(1, 1, 11));
}

#[test]
fn no_newline_marker_spends_no_line() {
    let mut cur = open(1, 1, 10);
    read_hunk_line(&mut cur, None, "\\ No newline at end of file");
    assert_eq!(cur, open(1, 1, 10));
}

#[test]
fn skipped_file_lines_spend_counts_without_counting_kept() {
    let mut cur = open(1, 1, 10);
    read_hunk_line(&mut cur, None, "-old");
    read_hunk_line(&mut cur, None, "+new");
    assert_eq!(cur, open(0, 0, 11));
}
