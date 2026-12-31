// codechi:test zut
//! `pattern_variables` finds the `final` / `var` variables of patterns.

use super::pattern_variables::pattern_variables;

// Fork dart-local-scope.ts:349: `case Foo(:final value)` and `if (x case final y?)`.
#[test]
fn zit_case_and_if_case_variables() {
    assert_eq!(pattern_variables(b"case Foo(:final value):"), [(10, 16, 21)]);
    assert_eq!(pattern_variables(b"if (x case final y?)"), [(11, 17, 18)]);
}

// Fork dart-local-scope.ts:349: a guard's `when` ends the variable.
#[test]
fn zit_variable_before_when() {
    assert_eq!(pattern_variables(b"case var x when x > 0:"), [(5, 9, 10)]);
}

// Fork dart-local-scope.ts:347-348: the type of `final Foo? x = …` is no pattern variable, nor is `x`.
#[test]
fn zit_typed_declaration_is_not_a_pattern() {
    assert!(pattern_variables(b"final Foo? x = 1;").is_empty());
}
