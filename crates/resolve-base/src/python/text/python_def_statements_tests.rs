// codechi:test zit
use super::{python_def_statements, PythonDefStatement};

// Fork name-matcher.ts:28128-28169.
#[test]
fn zut_def_statements_skip_continuations_and_nested_body() {
    let lines = ["def f(", "    arg):", "    call(", "        name=value)", "    def inner():", "        hidden = 1", "    x = 1; y = 2", "    return x"].map(String::from);
    let (header, body) = python_def_statements(&lines, 1, 8);
    assert_eq!(header, " def f( arg):");
    assert_eq!(body, vec![
        PythonDefStatement { line: 3, statements: vec!["call(".into()], nested: None },
        PythonDefStatement { line: 5, statements: vec![], nested: Some("inner".into()) },
        PythonDefStatement { line: 7, statements: vec!["x = 1".into(), "y = 2".into()], nested: None },
    ]);
}
