// codechi:test zut
//! JS comment stripping: comments go, strings and templates stay.

use super::strip_js_comments::strip_js_comments;

#[test]
fn line_and_block_comments_are_removed() {
    assert_eq!(strip_js_comments("a // x\nb"), "a \nb");
    assert_eq!(strip_js_comments("a/* x */b"), "a b");
    assert_eq!(strip_js_comments("A/**/as B"), "A as B");
}

#[test]
fn comment_markers_inside_strings_and_templates_stay() {
    assert_eq!(
        strip_js_comments("'// not' + \"/* nor */\""),
        "'// not' + \"/* nor */\""
    );
    assert_eq!(
        strip_js_comments("`a // b ${x} /* c */`"),
        "`a // b ${x} /* c */`"
    );
    assert_eq!(strip_js_comments(r#""a\"//b" // c"#), r#""a\"//b" "#);
}

#[test]
fn an_unterminated_block_comment_swallows_the_rest() {
    assert_eq!(strip_js_comments("a /* open"), "a  ");
}
