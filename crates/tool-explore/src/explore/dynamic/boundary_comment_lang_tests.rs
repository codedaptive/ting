// codechi:test rit
use super::*;
use ::strip_comments::strip_comments::CommentLang;
#[test]
fn mappings_follow_the_scanner_languages() {
    assert_eq!(boundary_comment_lang("tsx"), Some(CommentLang::TypeScript));
    assert_eq!(boundary_comment_lang("objc"), Some(CommentLang::Java));
    assert_eq!(boundary_comment_lang("python"), Some(CommentLang::Python));
    assert_eq!(boundary_comment_lang("unknown"), None);
}
