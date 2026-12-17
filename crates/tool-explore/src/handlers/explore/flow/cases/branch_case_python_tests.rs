// codechi:test zit
use super::super::branch_fixture_tests::{find, parse};
use super::branch_case_python::branch_case_python;

#[test]
fn a_python_case_body_is_guarded_by_the_match_subject_and_the_written_pattern() {
    let text = "def f(kind):\n    match kind:\n        case \"x\":\n            run()\n        case _:\n            stop()\n";
    let tree = parse("python", text);
    let case = find(tree.root_node(), "case_clause");
    let body = find(case, "block");
    assert_eq!(
        branch_case_python(case, body, text).unwrap().text,
        "kind == \"x\""
    );
}

#[test]
fn a_python_case_pattern_is_not_a_guarded_body() {
    let text = "def f(kind):\n    match kind:\n        case \"x\":\n            run()\n        case _:\n            stop()\n";
    let tree = parse("python", text);
    let case = find(tree.root_node(), "case_clause");
    let pattern = find(case, "case_pattern");
    assert!(branch_case_python(case, pattern, text).is_none());
}
