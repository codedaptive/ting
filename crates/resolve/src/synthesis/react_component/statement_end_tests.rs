// codechi:test zut
use super::statement_end::statement_end;

// 4fdda779 frameworks/react.ts:1781-1807.

#[test]
fn semicolon_ends() {
    assert_eq!(statement_end("a = 1; b", 0, false), 5);
}

#[test]
fn closing_bracket_ends() {
    assert_eq!(statement_end("x } y", 0, false), 2);
}

#[test]
fn top_level_comma_ends_only_when_asked() {
    assert_eq!(statement_end("f(a, b), c", 0, true), 7);
    assert_eq!(statement_end("f(a, b), c", 0, false), 10);
}

#[test]
fn line_break_neither_line_continues_ends() {
    assert_eq!(statement_end("a\nb", 0, false), 1);
}

#[test]
fn operator_at_line_end_continues() {
    assert_eq!(statement_end("a +\nb", 0, false), 5);
}

#[test]
fn member_on_next_line_continues() {
    assert_eq!(statement_end("a\n  .b()", 0, false), 8);
}

#[test]
fn line_break_before_anything_read_continues() {
    assert_eq!(statement_end("\na", 0, false), 2);
}

#[test]
fn unclosed_bracket_runs_to_the_end() {
    assert_eq!(statement_end("f(a; b", 0, false), 6);
}
