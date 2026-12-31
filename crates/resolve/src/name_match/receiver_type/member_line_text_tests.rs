// codechi:test zut
//! One class-body line with its literals and comments cleaned out.

use super::member_line_text::member_line_text;

#[test]
fn a_lines_literals_and_comments_are_cleaned_out() {
    // (raw line, comment open at its start, expected code and comment open after it)
    for (raw, in_comment, expected) in [
        ("val a: A", false, Some(("val a: A", false))),
        ("val s = \"x // y\"", false, Some(("val s = \"\"", false))),
        ("char c = '{';", false, Some(("char c = \"\";", false))),
        ("int a; // note", false, Some(("int a; ", false))),
        ("int /* n */ a;", false, Some(("int   a;", false))),
        ("int a; /* open", false, Some(("int a; ", true))),
        ("still open", true, None),
        ("end */ int b;", true, Some((" int b;", false))),
        ("end */ int b; /* again", true, Some((" int b; ", true))),
    ] {
        let got = member_line_text(raw, in_comment);
        let got = got.as_ref().map(|(text, open)| (text.as_str(), *open));
        assert_eq!(got, expected, "{raw:?} {in_comment}");
    }
}
