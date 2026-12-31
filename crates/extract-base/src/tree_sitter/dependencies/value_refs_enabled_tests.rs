// codechi:test zut
use super::value_refs_enabled;
use ::shared::Language;
#[test]
fn zut_value_switch_erlang_and_cpp_are_outside_the_pinned_value_gate() {
    assert!(!value_refs_enabled(Language::Erlang, true));
    assert!(!value_refs_enabled(Language::Cpp, true));
    assert!(!value_refs_enabled(Language::Unknown, true));
    assert!(value_refs_enabled(Language::Typescript, true));
}

#[test]
fn zut_value_switch_typescript_disabled_has_no_value_refs() {
    assert!(!value_refs_enabled(Language::Typescript, false));
}

#[test]
fn zut_value_switch_rust_enabled_has_value_refs() {
    assert!(value_refs_enabled(Language::Rust, true));
}

#[test]
fn zut_value_switch_pascal_disabled_has_no_value_refs() {
    assert!(!value_refs_enabled(Language::Pascal, false));
}

#[test]
fn zut_value_switch_cpp_enabled_has_no_value_refs() {
    assert!(!value_refs_enabled(Language::Cpp, true));
}
