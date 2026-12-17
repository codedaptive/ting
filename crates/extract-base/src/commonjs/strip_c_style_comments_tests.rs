// codechi:test zut
use super::strip_c_style_comments;

fn strip(s: &str, single: bool) -> String {
    String::from_utf16_lossy(&strip_c_style_comments(&s.encode_utf16().collect::<Vec<u16>>(), single))
}

#[test]
fn blanks_comments_keeping_newlines_and_offsets() {
    // The `\r` before a newline is inside the `//` comment, so it is blanked too.
    let want = format!("a{}\nc {}\n{} f", " ".repeat(6), " ".repeat(4), " ".repeat(4));
    assert_eq!(strip("a // b\r\nc /* d\ne */ f", true), want);
    assert_eq!(strip("x /* open", true), "x        ");
}

#[test]
fn strings_hide_comment_markers() {
    assert_eq!(strip("'//' \"/*\" `a\n//b` x", true), "'//' \"/*\" `a\n//b` x");
    // Without single-quote strings the `'` is code, so the `//` after it is a comment.
    assert_eq!(strip("'//' x", false), "'     ");
    // An ordinary string ends at a newline.
    assert_eq!(strip("\"a\n// c", true), "\"a\n    ");
}
