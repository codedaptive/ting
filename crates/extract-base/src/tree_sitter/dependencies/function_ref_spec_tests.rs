// codechi:test zut
use super::function_ref_spec;
use ::shared::Language;
#[test]
fn specs_are_gated_and_cplusplus_requires_explicit_values() {
    assert!(function_ref_spec(Language::Erlang).is_none());
    assert!(function_ref_spec(Language::Arkts).is_none());
    let cpp = function_ref_spec(Language::Cpp).unwrap();
    assert!(cpp.address_only && cpp.ungated_initializers);
    assert_eq!(
        function_ref_spec(Language::Typescript).unwrap().ids,
        ["identifier", "shorthand_property_identifier"]
    );
}
