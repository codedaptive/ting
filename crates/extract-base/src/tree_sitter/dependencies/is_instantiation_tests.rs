// codechi:test zit
use super::{super::callable_test_support::CallableFixture, is_instantiation};
#[test]
fn default_kinds_and_configured_additions_are_additive() {
    let config = CallableFixture {
        instantiations: &["custom_new"],
        ..Default::default()
    };
    assert!(is_instantiation("new_expression", &config));
    assert!(is_instantiation("composite_literal", &config));
    assert!(is_instantiation("custom_new", &config));
    assert!(!is_instantiation("identifier", &config));
}
