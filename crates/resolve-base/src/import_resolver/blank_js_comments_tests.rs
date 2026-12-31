// codechi:test zut
//! `blank_js_comments`: comments go, positions and lines stay.

use super::blank_js_comments::blank_js_comments;

#[test]
fn blanks_line_and_block_comments_keeping_newlines() {
    let src = "a // x\n/* b\nc */ d";
    let out = blank_js_comments(src);
    assert_eq!(out.len(), src.len());
    assert_eq!(out.matches('\n').count(), 2);
    assert_eq!(out.replace(' ', ""), "a\n\nd");
}

#[test]
fn comment_markers_inside_strings_are_kept() {
    let src = "const u = 'http://x'; /* c */ const t = `// not`;";
    let out = blank_js_comments(src);
    assert!(out.contains("'http://x'") && out.contains("`// not`"));
    assert!(!out.contains("/* c */"));
}

#[test]
fn an_unterminated_block_comment_runs_to_the_end() {
    assert_eq!(blank_js_comments("a /* b").trim_end(), "a");
}

#[test]
fn a_regular_string_ends_at_a_newline() {
    let out = blank_js_comments("'open\n// gone\nx");
    assert!(!out.contains("gone"));
}
