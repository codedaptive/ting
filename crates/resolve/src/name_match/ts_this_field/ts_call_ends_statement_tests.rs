// codechi:test zut
use super::ts_call_ends_statement::ts_call_ends_statement;

/// Whether the call opening at the first `(` of `text`'s first line ends its statement.
fn ends(text: &str) -> bool {
    let lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    ts_call_ends_statement(&lines, 0, lines[0].find('(').unwrap())
}

// Fork name-matcher.ts:30433-30436: `;` or nothing after the closing `)`.
#[test]
fn zut_semicolon_or_line_end_ends() {
    assert!(ends("x = wrap(new A());"));
    assert!(ends("x = wrap(new A())"));
    assert!(ends("x = wrap(new A())\r"));
}
// Fork :30438: a member of what the call returns.
#[test]
fn zut_member_after_call_does_not_end() {
    assert!(!ends("x = wrap(new A()).event;"));
    assert!(!ends("x = wrap(new A())[0];"));
}
// Fork :30437-30438: the next non-blank line goes on with a member or an operator.
#[test]
fn zut_next_line_operator_does_not_end() {
    assert!(!ends("x = wrap(new A())\n  .event;"));
    assert!(!ends("x = wrap(new A())\n\n  as Other;"));
    assert!(!ends("x = wrap(new A())\n  ?? other;"));
    assert!(ends("x = wrap(new A())\n  y = 1;"));
    assert!(ends("x = wrap(new A())\n  assign();"));
}
// Fork :30437: only the three lines after the call's are looked at.
#[test]
fn zut_operator_four_lines_down_is_not_read() {
    assert!(ends("x = wrap(new A())\n\n\n\n  .event;"));
}
// Fork :30426-30430: parentheses inside strings are skipped; an unclosed string is not read.
#[test]
fn zut_strings_skipped_unclosed_rejects() {
    assert!(ends("x = wrap(new A(')', \"(\", `\\`(`));"));
    assert!(!ends("x = wrap(new A('unclosed);"));
}
// Fork :30422: a call spread over lines closes where its parentheses balance.
#[test]
fn zut_call_over_lines_closes() {
    assert!(ends("x = wrap(new A(\n  1,\n  2,\n));"));
}
// Fork :30422,30442: a call still open after twelve lines is not read.
#[test]
fn zut_call_open_past_twelve_lines_rejects() {
    assert!(!ends(&format!("x = wrap(new A(\n{});", "  1,\n".repeat(11) + ")")));
    assert!(ends(&format!("x = wrap(new A(\n{});", "  1,\n".repeat(10) + ")")));
}
