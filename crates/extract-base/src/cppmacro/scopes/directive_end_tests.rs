// codechi:test zut
use super::directive_end;

#[test]
fn names_the_directive_and_ends_at_its_newline() {
    assert_eq!(directive_end(b"#if X\n{", 0), (&b"if"[..], 5));
    assert_eq!(directive_end(b"# \tendif\n", 0), (&b"endif"[..], 8));
    assert_eq!(directive_end(b"#\n", 0), (&b""[..], 1));
}

#[test]
fn runs_through_continuations_comments_and_strings() {
    assert_eq!(directive_end(b"#define A {\\\n }\nx", 0).1, 15);
    assert_eq!(directive_end(b"#define A {\\\r\n }\r\nx", 0).1, 17);
    assert_eq!(directive_end(b"#if A /* \n */ B\nx", 0).1, 15);
    assert_eq!(directive_end(b"#error Don't \"\n\" x\n", 0).1, 14);
}
