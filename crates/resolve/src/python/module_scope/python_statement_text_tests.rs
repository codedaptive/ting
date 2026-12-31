// codechi:test zut
use super::python_statement_text;

fn lines(text: &str) -> Vec<String> {
    text.split('\n').map(String::from).collect()
}

// Fork name-matcher.ts:1289: a statement takes the lines up to the next statement start, joined by newlines.
#[test]
fn zut_statement_text_joins_continuation_lines() {
    let lines = lines("x = f(\n    1)\ny = 2");
    let starts = [true, false, true];
    assert_eq!(python_statement_text(&lines, &starts, 0), "x = f(\n    1)");
    assert_eq!(python_statement_text(&lines, &starts, 2), "y = 2");
    assert_eq!(python_statement_text(&lines, &starts, 7), "");
}
