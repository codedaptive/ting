//! The fork's scanner differs from the language grammar in these two cases.
//! Keep the fork's answers visible until its behavior changes (ADR 0010).

use strip_comments_languages::{strip_comments_for_regex, CommentLang};

#[test]
fn a_rust_lifetime_hides_the_rest_of_the_line_from_the_scanner() {
    // A parser would blank the comment. The scanner takes the apostrophe as a character literal.
    let src = "fn f<'a>(x: &str) // note: helper()\nfn g() {}\n";
    assert_eq!(strip_comments_for_regex(src, CommentLang::Rust), src);
}

#[test]
fn swift_stops_at_the_first_closing_marker() {
    // Swift nests block comments. The scanner leaves the outer comment's tail visible.
    let src = "/* a /* b */ c: hidden() */ real()\n";
    let expected = src.replace("/* a /* b */", &" ".repeat("/* a /* b */".len()));
    assert_eq!(strip_comments_for_regex(src, CommentLang::Swift), expected);
}
