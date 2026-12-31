// codechi:test zut
//! Sibling tests of `is_objc_exposed` (fork `isObjcExposed`, swift-objc-bridge.ts): `@objc` on its own or with a custom
//! name exposes; `@nonobjc` vetoes; `@objcMembers` and longer words are not the attribute (swift-objc-bridge.ts 273–276;
//! swift-objc-bridge.test.ts 174–188).

use super::is_objc_exposed::is_objc_exposed;

#[test]
fn objc_exposes_on_its_own_or_with_a_custom_name() {
    assert!(is_objc_exposed("@objc func play() {}"));
    assert!(is_objc_exposed("@objc(custom:) func play(_ x: Int) {}"));
}

#[test]
fn objc_members_and_longer_words_are_not_the_attribute() {
    assert!(!is_objc_exposed("@objcMembers class Chart {"));
    assert!(!is_objc_exposed("@objcFoo func play() {}"));
}

#[test]
fn nonobjc_vetoes_objc_and_a_longer_word_does_not() {
    assert!(!is_objc_exposed("@nonobjc @objc func play() {}"));
    assert!(is_objc_exposed("@nonobjcFoo\n@objc func play() {}"));
}

#[test]
fn a_declaration_without_the_attribute_is_not_exposed() {
    // swift-objc-bridge.test.ts 182–184.
    assert!(!is_objc_exposed("func play() {}"));
    assert!(!is_objc_exposed("public func foo() {}"));
    assert!(!is_objc_exposed(""));
}

#[test]
fn an_attribute_on_a_line_above_the_declaration_exposes_it() {
    assert!(is_objc_exposed("@objc\n\nfunc play() {}"));
    assert!(!is_objc_exposed("@nonobjc\n@objc\nfunc play() {}"));
}
