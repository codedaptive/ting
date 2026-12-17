// codechi:test rit
//! A TS/JS class's head (fork 4fdda779 name-matcher.ts:23174-23189).

use super::ts_class_head::ts_class_head;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn head(lines: &[&str], name: &str) -> String {
    let lines: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    let cls = node("cls", NodeKind::Class, name, name, "src/a.ts", Language::Typescript, 1);
    ts_class_head(&lines, &cls)
}

#[test]
fn zut_type_parameters_and_arguments_are_left_out() {
    assert_eq!(
        head(&["class EditorPane<M extends object = object> extends Composite<M> {"], "EditorPane"),
        "class EditorPane extends Composite "
    );
}

#[test]
fn zut_a_decorator_above_the_keyword_is_skipped() {
    assert_eq!(head(&["@decorate({x: 1})", "class A extends B {}"], "A"), "class A extends B ");
}

#[test]
fn zut_a_wrapped_head_is_joined_with_a_space() {
    assert_eq!(head(&["class A", "  extends B", "{"], "A"), "class A   extends B ");
}
