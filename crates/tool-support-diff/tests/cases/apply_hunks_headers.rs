use super::*;

#[test]
fn header_like_body_lines_stay_with_their_hunk() {
    let mut files = [bare("x.ts"), bare("y.ts")];
    apply_hunks(&mut files, "diff --git a/x.ts b/x.ts\n+++ b/x.ts\n@@ -4,2 +4,2 @@\n--- a/x.ts\n-gone\n+kept\n+++ b/y.ts\n@@ -10 +11 @@\n-old x\n+new x\ndiff --git a/y.ts b/y.ts\n+++ b/y.ts\n@@ -3 +3 @@\n-old y\n+new y\n");
    assert_eq!(
        files[0].ranges,
        vec![LineRange { start: 4, end: 5, deletion: false }, LineRange { start: 11, end: 11, deletion: false }]
    );
    assert_eq!(
        files[0].hunks[0].lines,
        vec![
            HunkLine { n: None, sign: '-', text: "-- a/x.ts".into() },
            HunkLine { n: None, sign: '-', text: "gone".into() },
            HunkLine { n: Some(4), sign: '+', text: "kept".into() },
            HunkLine { n: Some(5), sign: '+', text: "++ b/y.ts".into() },
        ]
    );
    assert_eq!(files[1].ranges, vec![LineRange { start: 3, end: 3, deletion: false }]);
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
    assert_eq!(files[0].hunks[0].lines, vec![HunkLine { n: None, sign: '-', text: "old".into() }]);
    assert_eq!(files[1].ranges, vec![LineRange { start: 3, end: 3, deletion: false }]);
    assert_eq!(files[1].hunks[0].lines[1], HunkLine { n: Some(3), sign: '+', text: "new y".into() });
}

#[test]
fn matches_quoted_and_tab_suffixed_header_paths() {
    let mut files = [bare("café.ts"), bare("a name.ts")];
    apply_hunks(&mut files, "diff --git a/x b/x\n+++ \"b/caf\\303\\251.ts\"\n@@ -0,0 +1 @@\n+x\ndiff --git a/y b/y\n+++ b/a name.ts\t\n@@ -0,0 +2 @@\n+y\n");
    assert_eq!(files[0].ranges, vec![LineRange { start: 1, end: 1, deletion: false }]);
    assert_eq!(files[1].ranges, vec![LineRange { start: 2, end: 2, deletion: false }]);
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
        Some(HunkShape { removed: 2, blank_added: vec![], removed_all_blank: true })
    );
    assert_eq!(
        files[0].hunks[1].shape,
        Some(HunkShape { removed: 2, blank_added: vec![1], removed_all_blank: false })
    );
    assert_eq!(
        files[0].hunks[2].shape,
        Some(HunkShape { removed: 0, blank_added: vec![2], removed_all_blank: false })
    );
}

#[path = "apply_hunks_limits.rs"]
mod limits;

#[test]
fn malformed_quotes_keep_the_raw_name_and_invalid_octets_decode_lossily() {
    for header in [r#""b/open"#, r#""b/\q""#, r#""b/\40""#, r#""b/\400""#, r#""b/\378""#] {
        let mut files = [bare(header)];
        apply_hunks(&mut files, &format!("+++ {header}\n@@ -0,0 +1 @@\n+added\n"));
        assert_eq!(files[0].ranges.len(), 1, "{header}");
    }
    let mut files = [bare("bad�.ts"), bare("a\tb.ts")];
    apply_hunks(&mut files, "+++ \"b/bad\\377.ts\"\n@@ -0,0 +1 @@\n+x\n+++ \"b/a\\tb.ts\"\n@@ -0,0 +2 @@\n+y\n");
    assert!(files.iter().all(|f| f.ranges.len() == 1));
}
