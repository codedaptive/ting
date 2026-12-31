// codechi:test zut
//! `strip_wrapping`.

use super::strip_wrapping::strip_wrapping;

#[test]
fn strips_quotes_and_unmatched_brackets_but_keeps_path_brackets() {
    assert_eq!(strip_wrapping("`src/a.ts`"), ("src/a.ts", None));
    assert_eq!(strip_wrapping("(see"), ("see", None));
    assert_eq!(strip_wrapping("src/foo.ts)."), ("src/foo.ts", None));
    assert_eq!(
        strip_wrapping("src/(protected)/a.ts"),
        ("src/(protected)/a.ts", None)
    );
    assert_eq!(strip_wrapping("[id]/a.ts"), ("[id]/a.ts", None));
    assert_eq!(strip_wrapping("<a.ts>"), ("a.ts", None));
    assert_eq!(strip_wrapping("\"'"), ("", None));
}

#[test]
fn splits_off_a_trailing_line_reference() {
    assert_eq!(strip_wrapping("a.ts:243"), ("a.ts", Some((243, 243))));
    assert_eq!(strip_wrapping("a.ts:40-12"), ("a.ts", Some((12, 40))));
    assert_eq!(strip_wrapping("a.ts#L88-L120"), ("a.ts", Some((88, 120))));
    assert_eq!(strip_wrapping("a.ts#L88-120"), ("a.ts", Some((88, 120))));
    assert_eq!(strip_wrapping("a.ts#L7"), ("a.ts", Some((7, 7))));
    // A reference that is no line number still leaves the path.
    assert_eq!(strip_wrapping("a.ts:0"), ("a.ts", None));
    assert_eq!(
        strip_wrapping("gen_server:call/2"),
        ("gen_server:call/2", None)
    );
}
