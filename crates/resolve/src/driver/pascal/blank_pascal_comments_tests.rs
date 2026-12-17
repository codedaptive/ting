// codechi:test zut
use super::blank_pascal_comments;

#[test]
fn zut_blank_pascal_comments() {
    let rows = [
        ("X := 1; // note", "X := 1;  "),
        ("A {x} B (* y *) C", "A   B   C"),
        ("{$IFDEF X}Y", " Y"),
        ("plain", "plain"),
    ];
    for (line, expected) in rows {
        assert_eq!(blank_pascal_comments(line), expected, "{line}");
    }
}
