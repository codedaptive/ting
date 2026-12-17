// codechi:test zut
//! Code families: web, native, python and the like cross; config and markup never do.

use super::crosses_code_boundary;
use ::shared::Language::*;

#[test]
fn different_code_families_cross() {
    assert!(crosses_code_boundary(Typescript, Python));
    assert!(crosses_code_boundary(Swift, Python));
    assert!(crosses_code_boundary(Go, Rust));
    assert!(crosses_code_boundary(Typescript, Swift));
}

#[test]
fn one_family_or_a_config_language_does_not_cross() {
    assert!(!crosses_code_boundary(Typescript, Vue));
    assert!(!crosses_code_boundary(Swift, Objc));
    assert!(!crosses_code_boundary(Lua, Luau));
    assert!(!crosses_code_boundary(Yaml, Python));
    assert!(!crosses_code_boundary(Python, Xml));
    assert!(!crosses_code_boundary(Python, Python));
}
