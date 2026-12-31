// codechi:test zut
use super::line_text;

#[test]
fn zut_line_text() {
    let lines = vec!["one".to_string(), "two".to_string()];
    let rows = [(1, "one"), (2, "two"), (0, ""), (3, "")];
    for (line, expected) in rows {
        assert_eq!(line_text(&lines, line), expected, "line {line}");
    }
}
