// codechi:test zit
use super::apply_hunks::apply_hunks;
use super::{ChangeStatus, ChangedFile, Hunk, HunkLine, HunkShape, LineRange};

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
    apply_hunks(
        &mut files,
        "diff --git a/x.ts b/x.ts\n--- a/x.ts\n+++ b/x.ts\n@@ -7 +7 @@\n-old\n+new\n",
    );
    let range = LineRange {
        start: 7,
        end: 7,
        deletion: false,
    };
    assert_eq!(files[0].ranges, vec![range]);
    assert_eq!(
        files[0].hunks,
        vec![Hunk {
            range,
            lines: vec![
                HunkLine {
                    n: None,
                    sign: '-',
                    text: "old".into()
                },
                HunkLine {
                    n: Some(7),
                    sign: '+',
                    text: "new".into()
                },
            ],
            dropped: 0,
            shape: Some(HunkShape {
                removed: 1,
                blank_added: vec![],
                removed_all_blank: false
            })
        }]
    );
}

#[test]
fn records_deletion_gaps_including_top_of_file() {
    let mut files = [bare("x.ts")];
    apply_hunks(
        &mut files,
        "+++ b/x.ts\n@@ -1,2 +0,0 @@\n-first\n-second\n@@ -5,2 +4,0 @@\n-one\n-two\n",
    );
    assert_eq!(
        files[0].ranges,
        vec![
            LineRange {
                start: 0,
                end: 0,
                deletion: true
            },
            LineRange {
                start: 4,
                end: 4,
                deletion: true
            }
        ]
    );
    assert_eq!(
        files[0].hunks[0].range,
        LineRange {
            start: 0,
            end: 0,
            deletion: true
        }
    );
    assert_eq!(
        files[0].hunks[1].range,
        LineRange {
            start: 4,
            end: 4,
            deletion: true
        }
    );
}

#[test]
fn context_and_no_newline_marker_do_not_corrupt_line_numbers() {
    let mut files = [bare("x.ts")];
    apply_hunks(
        &mut files,
        "+++ b/x.ts\n@@ -4,3 +4,3 @@\n context\n-old\n\\ No newline at end of file\n+new\n tail\n",
    );
    assert_eq!(
        files[0].ranges,
        vec![LineRange {
            start: 4,
            end: 6,
            deletion: false
        }]
    );
    assert_eq!(
        files[0].hunks[0].lines,
        vec![
            HunkLine {
                n: None,
                sign: '-',
                text: "old".into()
            },
            HunkLine {
                n: Some(5),
                sign: '+',
                text: "new".into()
            },
        ]
    );
}

#[test]
fn header_like_body_lines_stay_with_their_hunk() {
    let mut files = [bare("x.ts"), bare("y.ts")];
    apply_hunks(&mut files, "diff --git a/x.ts b/x.ts\n+++ b/x.ts\n@@ -4,2 +4,2 @@\n--- a/x.ts\n-gone\n+kept\n+++ b/y.ts\n@@ -10 +11 @@\n-old x\n+new x\ndiff --git a/y.ts b/y.ts\n+++ b/y.ts\n@@ -3 +3 @@\n-old y\n+new y\n");
    assert_eq!(
        files[0].ranges,
        vec![
            LineRange {
                start: 4,
                end: 5,
                deletion: false
            },
            LineRange {
                start: 11,
                end: 11,
                deletion: false
            }
        ]
    );
    assert_eq!(
        files[0].hunks[0].lines,
        vec![
            HunkLine {
                n: None,
                sign: '-',
                text: "-- a/x.ts".into()
            },
            HunkLine {
                n: None,
                sign: '-',
                text: "gone".into()
            },
            HunkLine {
                n: Some(4),
                sign: '+',
                text: "kept".into()
            },
            HunkLine {
                n: Some(5),
                sign: '+',
                text: "++ b/y.ts".into()
            },
        ]
    );
    assert_eq!(
        files[1].ranges,
        vec![LineRange {
            start: 3,
            end: 3,
            deletion: false
        }]
    );
}

#[test]
fn skipped_file_bodies_cannot_impersonate_headers() {
    let mut files = [bare("x.ts")];
    apply_hunks(&mut files, "diff --git a/unknown b/unknown\n+++ b/unknown\n@@ -0,0 +1 @@\n+++ b/x.ts\n@@ -1 +1 @@\n-old\n+new\ndiff --git a/dead b/dead\n+++ /dev/null\n@@ -0,0 +1 @@\n+++ b/x.ts\n@@ -1 +1 @@\n-old\n+new\n");
    assert_eq!(files[0].ranges, vec![]);
    assert_eq!(files[0].hunks, vec![]);
}

#[test]
fn diff_header_closes_even_an_incomplete_hunk() {
    let mut files = [bare("x.ts"), bare("y.ts")];
    apply_hunks(&mut files, "diff --git a/x.ts b/x.ts\n+++ b/x.ts\n@@ -1,3 +1,3 @@\n-old\ndiff --git a/y.ts b/y.ts\n+++ b/y.ts\n@@ -3 +3 @@\n-old y\n+new y\n");
    assert_eq!(
        files[0].hunks[0].lines,
        vec![HunkLine {
            n: None,
            sign: '-',
            text: "old".into()
        }]
    );
    assert_eq!(
        files[1].ranges,
        vec![LineRange {
            start: 3,
            end: 3,
            deletion: false
        }]
    );
    assert_eq!(
        files[1].hunks[0].lines[1],
        HunkLine {
            n: Some(3),
            sign: '+',
            text: "new y".into()
        }
    );
}

#[test]
fn matches_quoted_and_tab_suffixed_header_paths() {
    let mut files = [bare("café.ts"), bare("a name.ts")];
    apply_hunks(&mut files, "diff --git a/x b/x\n+++ \"b/caf\\303\\251.ts\"\n@@ -0,0 +1 @@\n+x\ndiff --git a/y b/y\n+++ b/a name.ts\t\n@@ -0,0 +2 @@\n+y\n");
    assert_eq!(
        files[0].ranges,
        vec![LineRange {
            start: 1,
            end: 1,
            deletion: false
        }]
    );
    assert_eq!(
        files[1].ranges,
        vec![LineRange {
            start: 2,
            end: 2,
            deletion: false
        }]
    );
}

#[test]
fn shape_distinguishes_blank_removals_mixed_removals_and_no_removals() {
    let mut files = [bare("x")];
    apply_hunks(
        &mut files,
        "+++ b/x\n@@ -1,2 +0,0 @@\n- \n-\t\n@@ -3,2 +1 @@\n- \n-text\n+\t\n@@ -5,0 +2 @@\n+ \n",
    );
    assert_eq!(
        files[0].hunks[0].shape,
        Some(HunkShape {
            removed: 2,
            blank_added: vec![],
            removed_all_blank: true
        })
    );
    assert_eq!(
        files[0].hunks[1].shape,
        Some(HunkShape {
            removed: 2,
            blank_added: vec![1],
            removed_all_blank: false
        })
    );
    assert_eq!(
        files[0].hunks[2].shape,
        Some(HunkShape {
            removed: 0,
            blank_added: vec![2],
            removed_all_blank: false
        })
    );
}

#[test]
fn twenty_fifth_hunk_line_is_dropped_but_contributes_to_shape() {
    let mut files = [bare("x")];
    let patch = format!("+++ b/x\n@@ -0,0 +1,25 @@\n{}+ \n", "+value\n".repeat(24));
    apply_hunks(&mut files, &patch);
    let h = &files[0].hunks[0];
    assert_eq!(
        files[0].ranges,
        vec![LineRange {
            start: 1,
            end: 25,
            deletion: false
        }]
    );
    assert_eq!(h.lines.len(), 24);
    assert_eq!(
        h.lines[23],
        HunkLine {
            n: Some(24),
            sign: '+',
            text: "value".into()
        }
    );
    assert_eq!(h.dropped, 1);
    assert_eq!(
        h.shape,
        Some(HunkShape {
            removed: 0,
            blank_added: vec![25],
            removed_all_blank: false
        })
    );
}

#[test]
fn removed_lines_past_hunk_cap_still_count_in_shape() {
    let mut files = [bare("x")];
    let patch = format!(
        "+++ b/x\n@@ -1,25 +0,0 @@\n{}-nonblank\n",
        "- \n".repeat(24)
    );
    apply_hunks(&mut files, &patch);
    let h = &files[0].hunks[0];
    assert_eq!(h.lines.len(), 24);
    assert_eq!(h.dropped, 1);
    assert_eq!(
        h.shape,
        Some(HunkShape {
            removed: 25,
            blank_added: vec![],
            removed_all_blank: false
        })
    );
}

#[test]
fn two_hundred_first_file_line_is_dropped_but_shape_still_counts_it() {
    let mut files = [bare("x"), bare("y")];
    let mut patch = String::from("diff --git a/x b/x\n+++ b/x\n");
    for _ in 0..8 {
        patch.push_str("@@ -0,0 +1,24 @@\n");
        patch.push_str(&"+value\n".repeat(24));
    }
    patch.push_str("@@ -0,0 +201,9 @@\n");
    patch.push_str(&"+value\n".repeat(8));
    patch.push_str("+ \ndiff --git a/y b/y\n+++ b/y\n@@ -0,0 +1 @@\n+y\n");
    apply_hunks(&mut files, &patch);
    assert_eq!(files[0].hunks.len(), 9);
    assert_eq!(files[0].hunks[7].lines.len(), 24);
    assert_eq!(files[0].hunks[8].lines.len(), 8);
    assert_eq!(
        files[0].hunks[8].lines[7],
        HunkLine {
            n: Some(208),
            sign: '+',
            text: "value".into()
        }
    );
    assert_eq!(files[0].hunks[8].dropped, 1);
    assert_eq!(
        files[0].hunks[8].shape,
        Some(HunkShape {
            removed: 0,
            blank_added: vec![209],
            removed_all_blank: false
        })
    );
    assert_eq!(
        files[0].ranges[8],
        LineRange {
            start: 201,
            end: 209,
            deletion: false
        }
    );
    assert_eq!(files[1].hunks[0].lines.len(), 1);
    assert_eq!(files[1].hunks[0].dropped, 0);
}

#[test]
fn added_line_of_only_byte_order_mark_is_blank_as_js_trim_reads_it() {
    let mut files = [bare("x")];
    apply_hunks(&mut files, "+++ b/x\n@@ -0,0 +3 @@\n+\u{feff}\n");
    assert_eq!(
        files[0].hunks[0].shape,
        Some(HunkShape {
            removed: 0,
            blank_added: vec![3],
            removed_all_blank: false
        })
    );
}

#[test]
fn removed_line_of_only_next_line_is_not_blank_as_js_trim_reads_it() {
    let mut files = [bare("x")];
    apply_hunks(&mut files, "+++ b/x\n@@ -4 +3,0 @@\n-\u{85}\n");
    assert_eq!(
        files[0].hunks[0].shape,
        Some(HunkShape {
            removed: 1,
            blank_added: vec![],
            removed_all_blank: false
        })
    );
}
