// codechi:test zut
use super::python_statement_starts;

/// Fork name-matcher.ts:573-585: brackets and backslashes continue a statement, quoted brackets do not.
#[test]
fn zut_python_statement_starts_continuations_and_strings() {
    let lines = ["x = ('[',", "  2)", "y = 1 + \\", "  2", "z = ')'", "done()"]
        .into_iter().map(String::from).collect::<Vec<_>>();
    assert_eq!(python_statement_starts(&lines), [true, false, true, false, true, true]);
}
