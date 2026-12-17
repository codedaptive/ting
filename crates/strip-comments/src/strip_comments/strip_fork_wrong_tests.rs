// codechi:test zit
//! Cases where the fork's stripper is wrong for Swift or Rust. Each is two tests: one pins the fork's answer (this
//! port matches the fork), one is `#[ignore]`d and holds the correct answer for parity to hold the fork against.

use super::{strip_comments_for_regex, CommentLang};

/// `fn f<'a>(x: &str)`: a lifetime's `'` opens a "character literal" that runs to the line's end when no second `'`
/// follows, so a comment after it stays visible.
const LIFETIME_SRC: &str = "fn f<'a>(x: &str) // note: helper()\nfn g() {}\n";

#[test]
fn rust_lifetime_hides_the_comment_fork_answer() {
    let out = strip_comments_for_regex(LIFETIME_SRC, CommentLang::Rust);
    assert!(
        out.contains("// note: helper()"),
        "the fork leaves the comment: {out:?}"
    );
}

#[test]
#[ignore = "fork wrong: the correct answer blanks the comment (a lifetime is not a character literal)"]
fn rust_lifetime_hides_the_comment_correct_answer() {
    let out = strip_comments_for_regex(LIFETIME_SRC, CommentLang::Rust);
    let want = LIFETIME_SRC.replace("// note: helper()", &" ".repeat("// note: helper()".len()));
    assert_eq!(out, want);
}

/// Swift nests block comments; the fork's Swift stripper ends one at the first `*/`.
const NESTED_SRC: &str = "/* a /* b */ c: hidden() */ real()\n";

#[test]
fn swift_nested_block_comment_fork_answer() {
    let out = strip_comments_for_regex(NESTED_SRC, CommentLang::Swift);
    assert!(
        out.contains("hidden()"),
        "the fork ends the comment at the first `*/`: {out:?}"
    );
}

#[test]
#[ignore = "fork wrong: Swift block comments nest, so the whole of it is blanked and `real()` stays"]
fn swift_nested_block_comment_correct_answer() {
    let out = strip_comments_for_regex(NESTED_SRC, CommentLang::Swift);
    assert!(!out.contains("hidden()") && out.contains("real()"));
}
