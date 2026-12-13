use super::*;

#[test]
fn twenty_fifth_hunk_line_is_dropped_but_contributes_to_shape() {
    let mut files = [bare("x")];
    let patch = format!("+++ b/x\n@@ -0,0 +1,25 @@\n{}+ \n", "+value\n".repeat(24));
    apply_hunks(&mut files, &patch);
    let h = &files[0].hunks[0];
    assert_eq!(files[0].ranges, vec![LineRange { start: 1, end: 25, deletion: false }]);
    assert_eq!(h.lines.len(), 24);
    assert_eq!(h.lines[23], HunkLine { n: Some(24), sign: '+', text: "value".into() });
    assert_eq!(h.dropped, 1);
    assert_eq!(h.shape, Some(HunkShape { removed: 0, blank_added: vec![25], removed_all_blank: false }));
}

#[test]
fn removed_lines_past_hunk_cap_still_count_in_shape() {
    let mut files = [bare("x")];
    let patch = format!("+++ b/x\n@@ -1,25 +0,0 @@\n{}-nonblank\n", "- \n".repeat(24));
    apply_hunks(&mut files, &patch);
    let h = &files[0].hunks[0];
    assert_eq!(h.lines.len(), 24);
    assert_eq!(h.dropped, 1);
    assert_eq!(h.shape, Some(HunkShape { removed: 25, blank_added: vec![], removed_all_blank: false }));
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
    assert_eq!(files[0].hunks[8].lines[7], HunkLine { n: Some(208), sign: '+', text: "value".into() });
    assert_eq!(files[0].hunks[8].dropped, 1);
    assert_eq!(
        files[0].hunks[8].shape,
        Some(HunkShape { removed: 0, blank_added: vec![209], removed_all_blank: false })
    );
    assert_eq!(files[0].ranges[8], LineRange { start: 201, end: 209, deletion: false });
    assert_eq!(files[1].hunks[0].lines.len(), 1);
    assert_eq!(files[1].hunks[0].dropped, 0);
}

#[test]
fn added_line_of_only_byte_order_mark_is_blank_as_js_trim_reads_it() {
    let mut files = [bare("x")];
    apply_hunks(&mut files, "+++ b/x\n@@ -0,0 +3 @@\n+\u{feff}\n");
    assert_eq!(
        files[0].hunks[0].shape,
        Some(HunkShape { removed: 0, blank_added: vec![3], removed_all_blank: false })
    );
}

#[test]
fn removed_line_of_only_next_line_is_not_blank_as_js_trim_reads_it() {
    let mut files = [bare("x")];
    apply_hunks(&mut files, "+++ b/x\n@@ -4 +3,0 @@\n-\u{85}\n");
    assert_eq!(
        files[0].hunks[0].shape,
        Some(HunkShape { removed: 1, blank_added: vec![], removed_all_blank: false })
    );
}
