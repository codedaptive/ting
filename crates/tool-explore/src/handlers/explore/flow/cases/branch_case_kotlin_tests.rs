// codechi:test zit
use super::super::branch_fixture_tests::{find, parse};
use super::branch_case_kotlin::branch_case_kotlin;

#[test]
fn a_kotlin_when_body_is_guarded_by_the_unparenthesised_subject_and_its_conditions() {
    let text = "fun f(kind: String) {\n    when (kind) {\n        \"x\" -> run()\n        else -> stop()\n    }\n}\n";
    let tree = parse("kotlin", text);
    let entry = find(tree.root_node(), "when_entry");
    let body = find(entry, "control_structure_body");
    assert_eq!(
        branch_case_kotlin(entry, body, text).unwrap().text,
        "kind == \"x\""
    );
}

#[test]
fn a_kotlin_when_condition_is_not_a_guarded_body() {
    let text = "fun f(kind: String) {\n    when (kind) {\n        \"x\" -> run()\n        else -> stop()\n    }\n}\n";
    let tree = parse("kotlin", text);
    let entry = find(tree.root_node(), "when_entry");
    let condition = find(entry, "when_condition");
    assert!(branch_case_kotlin(entry, condition, text).is_none());
}
