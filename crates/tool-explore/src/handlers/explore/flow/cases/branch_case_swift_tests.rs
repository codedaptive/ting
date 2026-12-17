// codechi:test zit
use super::super::branch_fixture_tests::{find, parse};
use super::branch_case_swift::branch_case_swift;

#[test]
fn a_swift_case_body_is_guarded_by_the_switch_subject_and_the_written_pattern() {
    let text = "func f(kind: String) {\n    switch kind {\n    case \"x\":\n        run()\n    default:\n        stop()\n    }\n}\n";
    let tree = parse("swift", text);
    let entry = find(tree.root_node(), "switch_entry");
    let body = find(entry, "statements");
    assert_eq!(
        branch_case_swift(entry, body, text).unwrap().text,
        "kind == \"x\""
    );
}

#[test]
fn a_swift_case_pattern_is_not_a_guarded_statement() {
    let text = "func f(kind: String) {\n    switch kind {\n    case \"x\":\n        run()\n    default:\n        stop()\n    }\n}\n";
    let tree = parse("swift", text);
    let entry = find(tree.root_node(), "switch_entry");
    let pattern = find(entry, "switch_pattern");
    assert!(branch_case_swift(entry, pattern, text).is_none());
}
