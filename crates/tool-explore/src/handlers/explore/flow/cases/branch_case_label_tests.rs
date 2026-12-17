// codechi:test zit
use super::super::branch_fixture_tests::{find, parse};
use super::branch_case_label::branch_case_label;

#[test]
fn a_written_value_is_compared_with_the_subject_by_the_requested_equality() {
    let text = "kind;";
    let tree = parse("typescript", text);
    let subject = find(tree.root_node(), "identifier");
    let strict =
        branch_case_label(Some(subject), "'x'".into(), false, true, "default", text).unwrap();
    assert_eq!(strict.text, "kind === 'x'");
    let loose =
        branch_case_label(Some(subject), "1".into(), false, false, "default", text).unwrap();
    assert_eq!(loose.text, "kind == 1");
    assert!(!loose.negated);
}

#[test]
fn a_default_names_the_subject_or_stands_alone_and_nothing_written_is_no_guard() {
    let text = "kind;";
    let tree = parse("typescript", text);
    let subject = find(tree.root_node(), "identifier");
    assert_eq!(
        branch_case_label(Some(subject), String::new(), true, true, "default", text)
            .unwrap()
            .text,
        "kind: default"
    );
    assert_eq!(
        branch_case_label(None, String::new(), true, true, "default", text)
            .unwrap()
            .text,
        "default"
    );
    assert_eq!(
        branch_case_label(None, "x".into(), false, false, "default", text)
            .unwrap()
            .text,
        "x"
    );
    assert!(branch_case_label(None, String::new(), false, false, "default", text).is_none());
}
