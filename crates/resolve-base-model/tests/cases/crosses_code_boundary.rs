//! Code families: web, native, python and the like cross; config and markup never do.

use resolve_base_model::types::crosses_code_boundary;
use ::shared_model::Language::*;

#[test]
fn only_distinct_code_families_cross_boundaries() {
    assert!(crosses_code_boundary(Typescript, Python));
    assert!(crosses_code_boundary(Swift, Python));
    assert!(crosses_code_boundary(Go, Rust));
    assert!(crosses_code_boundary(Typescript, Swift));
    assert!(!crosses_code_boundary(Typescript, Vue));
    assert!(!crosses_code_boundary(Swift, Objc));
    assert!(!crosses_code_boundary(Lua, Luau));
    assert!(!crosses_code_boundary(Yaml, Python));
    assert!(!crosses_code_boundary(Python, Xml));
    assert!(!crosses_code_boundary(Python, Python));
}
