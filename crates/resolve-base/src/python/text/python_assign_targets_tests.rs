// codechi:test zut
use super::python_assign_targets;

// Fork name-matcher.ts:28096-28118.
#[test]
fn zut_assign_targets_unpack_annotation_augmented_and_chain() {
    assert_eq!(python_assign_targets("a, (b, c) = value"), vec!["a, (b, c)"]);
    assert_eq!(python_assign_targets("x: T = value"), vec!["x"]);
    assert_eq!(python_assign_targets("x += value"), vec!["x"]);
    assert_eq!(python_assign_targets("a = b = value"), vec!["a", "b"]);
}

#[test]
fn zut_assign_targets_compound_statement() {
    assert_eq!(python_assign_targets("if c: x = value"), vec!["x"]);
}

#[test]
fn zut_assign_targets_ignores_comparisons_walrus_lambda_and_nested_equals() {
    for statement in ["x == y", "x != y", "x <= y", "x >= y", "x := y", "lambda x=1: x", "f(x=1)"] {
        assert!(python_assign_targets(statement).is_empty(), "{statement}");
    }
}
