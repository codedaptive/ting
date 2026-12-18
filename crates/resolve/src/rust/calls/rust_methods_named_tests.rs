// codechi:test rit
//! Sibling unit tests of `rust_methods_named`: the Rust methods indexed under an owner name, matched by the owner's qualified
//! name. A method of another owner of the same name, a free function, and an owner that is only a name prefix are not among
//! them. A trait's own declaration is a method under its trait's name.

use super::rust_methods_named::rust_methods_named;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;

const SRC: &str = "pub struct Thing;\nimpl Thing {\n    pub fn get(&self) -> u8 {\n        1\n    }\n}\npub struct Other;\nimpl Other {\n    pub fn get(&self) -> u8 {\n        2\n    }\n}\npub trait Shape {\n    fn get(&self) -> u8;\n}\npub fn get() -> u8 {\n    3\n}\n";

/// The qualified names of the methods named `name` under `owner`, in `SRC`.
fn named(owner: &str, name: &str) -> Vec<String> {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    rust_methods_named(owner, name, cx)
        .into_iter()
        .map(|n| n.qualified_name)
        .collect()
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_owners_method_is_the_one_with_its_qualified_name() {
    assert_eq!(named("Thing", "get"), vec!["Thing::get".to_string()]);
}

/// Enhanced control (other owner): `Other::get` is not `Thing`'s, and the free `get` is no method at all.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn another_owners_method_of_the_same_name_is_not_this_owners() {
    assert_eq!(named("Other", "get"), vec!["Other::get".to_string()]);
}

/// Enhanced control (name prefix): `Thin` is a prefix of `Thing`, not its name, so it owns no method.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_owner_name_that_is_only_a_prefix_owns_no_method() {
    assert!(named("Thin", "get").is_empty());
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_trait_declaration_is_a_method_under_its_trait_name() {
    assert_eq!(named("Shape", "get"), vec!["Shape::get".to_string()]);
}
