// codechi:test zut
use super::*;

#[test]
fn no_named_callables_without_focus_omits_section() {
    assert!(!polymorphic_section_due(0, false));
}

#[test]
fn one_named_callable_without_focus_omits_section() {
    assert!(!polymorphic_section_due(1, false));
}

#[test]
fn two_named_callables_without_focus_include_section() {
    assert!(polymorphic_section_due(2, false));
}

#[test]
fn nine_named_callables_without_focus_include_section() {
    assert!(polymorphic_section_due(9, false));
}

#[test]
fn two_named_callables_with_focus_omit_section() {
    assert!(!polymorphic_section_due(2, true));
}

#[test]
fn no_named_callables_with_focus_omit_section() {
    assert!(!polymorphic_section_due(0, true));
}
