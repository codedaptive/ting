// codechi:test zut
use super::{line_kind::LineKind::{Header, Plain, Value}, line_kinds::line_kinds};

#[test]
fn zut_header_plain_and_value_lines() {
    let lines = ["  [mcp_servers.ccting]", "command = \"/ours\"", "", "# [x]", "[[t]]", "y = 1"];
    assert_eq!(line_kinds(lines), [Header, Plain, Plain, Plain, Header, Plain]);
}

#[test]
fn zut_bracket_lines_inside_a_multiline_value_are_value_lines() {
    let lines = ["args = [", "  [\"x\"],", "]", "[after]"];
    assert_eq!(line_kinds(lines), [Plain, Value, Value, Header]);
    let lines = ["note = '''", "[x]", "command = \"/ours\"", "'''", "[after]"];
    assert_eq!(line_kinds(lines), [Plain, Value, Value, Value, Header]);
}

#[test]
fn zut_lines_with_their_newlines_read_the_same() {
    let lines = ["note = \"\"\"\n", "[x]\n", "\"\"\"\n", "[after]\n"];
    assert_eq!(line_kinds(lines), [Plain, Value, Value, Header]);
}
