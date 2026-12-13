use tool_support_diff::{apply_hunks, ChangeStatus, ChangedFile, Hunk, HunkLine, HunkShape, LineRange};

fn bare(path: &str) -> ChangedFile {
    ChangedFile {
        path: path.into(),
        status: ChangeStatus::Modified,
        old_path: None,
        ranges: vec![],
        hunks: vec![],
        ranges_unread: false,
    }
}

#[test]
fn records_default_counts_and_text_with_post_image_numbers() {
    let mut files = [bare("x.ts")];
    apply_hunks(&mut files, "diff --git a/x.ts b/x.ts\n--- a/x.ts\n+++ b/x.ts\n@@ -7 +7 @@\n-old\n+new\n");
    let range = LineRange { start: 7, end: 7, deletion: false };
    assert_eq!(files[0].ranges, vec![range]);
    assert_eq!(
        files[0].hunks,
        vec![Hunk {
            range,
            lines: vec![
                HunkLine { n: None, sign: '-', text: "old".into() },
                HunkLine { n: Some(7), sign: '+', text: "new".into() },
            ],
            dropped: 0,
            shape: Some(HunkShape { removed: 1, blank_added: vec![], removed_all_blank: false })
        }]
    );
}

#[test]
fn records_deletion_gaps_including_top_of_file() {
    let mut files = [bare("x.ts")];
    apply_hunks(&mut files, "+++ b/x.ts\n@@ -1,2 +0,0 @@\n-first\n-second\n@@ -5,2 +4,0 @@\n-one\n-two\n");
    assert_eq!(
        files[0].ranges,
        vec![LineRange { start: 0, end: 0, deletion: true }, LineRange { start: 4, end: 4, deletion: true }]
    );
    assert_eq!(files[0].hunks[0].range, LineRange { start: 0, end: 0, deletion: true });
    assert_eq!(files[0].hunks[1].range, LineRange { start: 4, end: 4, deletion: true });
}

#[test]
fn context_and_no_newline_marker_do_not_corrupt_line_numbers() {
    let mut files = [bare("x.ts")];
    apply_hunks(
        &mut files,
        "+++ b/x.ts\n@@ -4,3 +4,3 @@\n context\n-old\n\\ No newline at end of file\n+new\n tail\n",
    );
    assert_eq!(files[0].ranges, vec![LineRange { start: 4, end: 6, deletion: false }]);
    assert_eq!(
        files[0].hunks[0].lines,
        vec![
            HunkLine { n: None, sign: '-', text: "old".into() },
            HunkLine { n: Some(5), sign: '+', text: "new".into() },
        ]
    );
}

#[path = "apply_hunks_headers.rs"]
mod headers;
