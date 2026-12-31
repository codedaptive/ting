// codechi:test zut
use super::covered_lines;

#[test]
fn covers_script_and_style_elements_line_to_line() {
    let src = b"<p/>\n<script lang=\"ts\">\nlet a\n</script>\n<style>\n.a{}</style><i/>\n<style>x</script>";
    assert_eq!(covered_lines(src), [(1, 3), (4, 5)], "an element runs to a closing tag of its own name");
}

#[test]
fn nothing_covered_without_elements() {
    assert!(covered_lines(b"<template><p/></template>").is_empty());
}

#[test]
fn a_self_closing_script_or_style_covers_nothing_and_does_not_run_on() {
    let src = b"<script src=\"a.js\" />\n<p/>\n<script>\nlet a\n</script>\n<style />\n<i/>\n<style>\n.a{}\n</style>";
    assert_eq!(covered_lines(src), [(2, 4), (7, 9)], "a self-closing tag has no body to cover");
}

#[test]
fn whitespace_before_the_closing_tag_s_bracket_still_closes() {
    assert_eq!(covered_lines(b"<style>\na{}\n</style >"), [(0, 2)]);
}
