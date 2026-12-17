// codechi:test zut
use super::python_assignment;

// Fork name-matcher.ts:608-630: chained assignments retain each target.
#[test]
fn zut_assignment_chained_targets() {
    let a = python_assignment("a = b = 1").unwrap();
    assert_eq!(a.targets, vec!["a ", " b "]);
    assert_eq!(a.value, " 1");
    assert!(!a.augmented);
}

// Fork name-matcher.ts:625-630: augmented writes are marked.
#[test]
fn zut_assignment_augmented() {
    let a = python_assignment("x += 1").unwrap();
    assert_eq!(a.targets, vec!["x "]);
    assert_eq!(a.value, " 1");
    assert!(a.augmented);
}

// Fork name-matcher.ts:620-624: comparisons and walrus do not assign.
#[test]
fn zut_assignment_comparisons_and_walrus() {
    for text in ["a == b", "a != b", "a <= b", "a >= b", "a := b"] {
        assert!(python_assignment(text).is_none(), "{text}");
    }
}

// Fork name-matcher.ts:615-620: quoted and nested equals are not operators.
#[test]
fn zut_assignment_ignores_nested_and_quoted_equals() {
    let a = python_assignment("x = f(k='=')").unwrap();
    assert_eq!(a.targets, vec!["x "]);
    assert_eq!(a.value, " f(k='=')");
}

// Fork name-matcher.ts:622-627: `<<=` and `//=` assign augmented; the two-character operator is cut whole.
#[test]
fn zut_assignment_shift_and_floor_division_are_augmented() {
    let shift = python_assignment("x <<= 1").unwrap();
    assert_eq!(shift.targets, vec!["x "]);
    assert!(shift.augmented);
    let floor = python_assignment("a //= 2").unwrap();
    assert_eq!(floor.targets, vec!["a "]);
    assert_eq!(floor.value, " 2");
}
