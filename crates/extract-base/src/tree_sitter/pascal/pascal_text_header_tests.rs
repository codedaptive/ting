// codechi:test zut
use super::PASCAL_TEXT_HEADER;

fn header(line: &str) -> Option<(String, String, usize)> {
    let m = PASCAL_TEXT_HEADER.captures(line)?;
    Some((m[1].to_string(), m[2].to_string(), m[0].encode_utf16().count()))
}

// The fork's PASCAL_TEXT_HEADER (tree-sitter.ts:807) evaluated by node: indentation, dotted name with generic groups,
// `class`, any case (ASCII folding only: `claſs` is no `class`), JavaScript's `\s` (U+FEFF yes, U+0085 no).
#[test]
fn matches_as_the_forks_regex() {
    let found = |indent: &str, name: &str, length: usize| Some((indent.to_string(), name.to_string(), length));
    assert_eq!(header("  procedure TFoo<T>.Bar<U>(X: Integer);"), found("  ", "TFoo<T>.Bar<U>", 26));
    assert_eq!(header("Class Function TFoo.Make: TFoo;"), found("", "TFoo.Make", 24));
    assert_eq!(header("\u{feff}procedure Run;"), found("\u{feff}", "Run", 14));
    assert_eq!(header("proceduRe A.B.C"), found("", "A.B.C", 15));
    assert_eq!(header("operator  Add("), found("", "Add", 13));
    assert_eq!(header("procedure\u{85}Run;"), None);
    assert_eq!(header("cla\u{17f}s procedure X;"), None);
    assert_eq!(header("procedure 1A"), None);
}
