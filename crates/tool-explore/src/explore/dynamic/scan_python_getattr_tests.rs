// codechi:test rit
use super::*;
use ::strip_comments::strip_comments::blank_string_contents;
use ::strip_comments::strip_comments::strip_comments_for_regex;
use ::strip_comments::strip_comments::CommentLang;
#[test]
fn assigned_callable_must_actually_be_called() {
    let text = "handler=getattr(self, name)\nhandler(arg)";
    let stripped =
        blank_string_contents(&strip_comments_for_regex(text, CommentLang::Python), None);
    let mut out = Vec::new();
    scan_python_getattr(&stripped, text, 20, &mut out).unwrap();
    assert_eq!(out[0].line, 20);
    assert_eq!(out[0].form, "getattr-assign");
}
