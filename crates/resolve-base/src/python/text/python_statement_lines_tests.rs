// codechi:test zit
use super::{python_def_statements, python_statement_lines, PythonDefStatement, PythonStatementLine};

fn entry(line: usize, text: &str, joined: &str, nested: Option<&str>) -> PythonStatementLine {
    PythonStatementLine { line, text: text.into(), joined: joined.into(), nested: nested.map(String::from) }
}

fn def_lines() -> [String; 9] {
    [
        "def f(a,",
        "      b):",
        "    x = 1 + \\",
        "        2",
        "    y = g(1,",
        "          2); z = 3",
        "    def inner():",
        "        hidden = 1",
        "    return x",
    ]
    .map(String::from)
}

// Fork `pythonScopeText` (name-matcher.ts:842-870): continuation lines join the open statement after a space, a
// trailing `\` stripped; the first line is the header, never a nested def; a nested body is skipped.
#[test]
fn zut_scope_shape_joins_continuations_and_skips_nested_body() {
    assert_eq!(python_statement_lines(&def_lines(), 1..=9, Some(1)), vec![
        entry(1, "def f(a,", "def f(a, b):", None),
        entry(3, "x = 1 + \\", "x = 1 +  2", None),
        entry(5, "y = g(1,", "y = g(1, 2); z = 3", None),
        entry(7, "def inner():", "def inner():", Some("inner")),
        entry(9, "return x", "return x", None),
    ]);
}

// Fork `pythonDefStatements` (name-matcher.ts:28128-28169): a continued line is dropped, its statements with it.
#[test]
fn zut_def_shape_drops_continued_lines() {
    let (header, body) = python_def_statements(&def_lines(), 1, 10);
    assert_eq!(header, " def f(a, b):");
    assert_eq!(body, vec![
        PythonDefStatement { line: 3, statements: vec!["x = 1 + \\".into()], nested: None },
        PythonDefStatement { line: 5, statements: vec!["y = g(1,".into()], nested: None },
        PythonDefStatement { line: 7, statements: vec![], nested: Some("inner".into()) },
        PythonDefStatement { line: 9, statements: vec!["return x".into()], nested: None },
    ]);
}

// A blank line ends a trailing `\` when scanned (fork :850, :855) and does not when skipped first (fork :28146).
#[test]
fn zut_blank_line_after_backslash_ends_it_only_when_scanned() {
    let lines = ["def f():", "    a = 1 \\", "", "    b = 2"].map(String::from);
    assert_eq!(python_statement_lines(&lines, 1..=4, Some(1)), vec![
        entry(1, "def f():", "def f():", None),
        entry(2, "a = 1 \\", "a = 1  ", None),
        entry(4, "b = 2", "b = 2", None),
    ]);
    assert_eq!(python_statement_lines(&lines, [2, 4], None), vec![entry(2, "a = 1 \\", "a = 1  b = 2", None)]);
    let (_, body) = python_def_statements(&lines, 1, 5);
    assert_eq!(body, vec![PythonDefStatement { line: 2, statements: vec!["a = 1 \\".into()], nested: None }]);
}

// The `own_header` line is never a nested def (fork :863); without one, a first `def` line hides all that is deeper.
#[test]
fn zut_own_header_is_not_nested() {
    let lines = ["def f():", "    def g(): pass", "        x = 1", "    y = 2"].map(String::from);
    assert_eq!(python_statement_lines(&lines, 1..=4, Some(1)), vec![
        entry(1, "def f():", "def f():", None),
        entry(2, "def g(): pass", "def g(): pass", Some("g")),
        entry(4, "y = 2", "y = 2", None),
    ]);
    assert_eq!(python_statement_lines(&lines, 1..=4, None), vec![entry(1, "def f():", "def f():", Some("f"))]);
}

// Fork :828, :28140: a nested header's indent counts characters, so the 1-character U+3000 indent of `def g():` is
// below the 2-space line after it, which lies in `g`'s body (3 bytes would leave it outside).
#[test]
fn zut_nested_indent_counts_characters() {
    let lines = ["def f():", "\u{3000}def g():", "  x = 1"].map(String::from);
    assert_eq!(python_statement_lines(&lines, 1..=3, Some(1)), vec![
        entry(1, "def f():", "def f():", None),
        entry(2, "def g():", "def g():", Some("g")),
    ]);
}

// Fork :28166: a line's statements split on `;`, strings blanked first so a `;` in a string splits nothing.
#[test]
fn zut_def_shape_splits_on_semicolons_outside_strings() {
    let lines = ["def f():", "    s = \"a;b\"; t = 1;"].map(String::from);
    let (_, body) = python_def_statements(&lines, 1, 3);
    assert_eq!(body, vec![PythonDefStatement {
        line: 2,
        statements: vec!["s = \"   \"".into(), "t = 1".into()],
        nested: None
    }]);
}
