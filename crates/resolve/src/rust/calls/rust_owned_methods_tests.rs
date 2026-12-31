// codechi:test rit
//! Sibling unit tests of `rust_owned_methods`: the methods a looked-up type owns, a trait's own declaration never among them,
//! and a namesake type in another file never lending its methods to this one.

use super::rust_owned_methods::rust_owned_methods;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::ReferenceKind;

const LIB: &str = "pub struct Thing;\nimpl Thing {\n    pub fn get(&self) -> u8 {\n        1\n    }\n}\npub trait Shape {\n    fn get(&self) -> u8;\n}\nimpl Shape for Thing {\n    fn get(&self) -> u8 {\n        2\n    }\n}\n";

fn refer(source: &str) -> ::resolve_base::types::UnresolvedRef {
    source_ref(
        source,
        "pub struct Thing",
        "get",
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    )
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_types_methods_are_its_inherent_and_trait_impl_methods() {
    let ctx = rust_project(&[("src/lib.rs", LIB)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let thing = declared(&ctx, "src/lib.rs", "Thing");
    let owned = rust_owned_methods(
        "Thing",
        "get",
        std::slice::from_ref(&thing),
        &refer(LIB),
        cx,
    );
    assert_eq!(
        owned.len(),
        2,
        "{:?}",
        owned
            .iter()
            .map(|n| n.qualified_name.clone())
            .collect::<Vec<_>>()
    );
    assert!(owned.iter().all(|n| n.qualified_name == "Thing::get"));
}

/// Enhanced control (trait declaration): a trait's own `get` is no type's method, so a trait name owns nothing.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_trait_declaration_is_no_owned_method() {
    let ctx = rust_project(&[("src/lib.rs", LIB)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    assert!(rust_owned_methods("Shape", "get", &[], &refer(LIB), cx).is_empty());
}

/// Enhanced control (namesake in another file): `src/other.rs`'s own `Thing` owns its `get`, so this file's `Thing` does
/// not take it.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_namesake_type_in_another_file_does_not_lend_its_methods() {
    let other =
        "pub struct Thing;\nimpl Thing {\n    pub fn get(&self) -> u8 {\n        3\n    }\n}\n";
    let lib =
        "pub struct Thing;\nimpl Thing {\n    pub fn get(&self) -> u8 {\n        1\n    }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", lib), ("src/other.rs", other)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let thing = declared(&ctx, "src/lib.rs", "Thing");
    let owned: Vec<Node> = rust_owned_methods(
        "Thing",
        "get",
        std::slice::from_ref(&thing),
        &refer(lib),
        cx,
    );
    assert_eq!(
        owned.len(),
        1,
        "{:?}",
        owned
            .iter()
            .map(|n| n.file_path.clone())
            .collect::<Vec<_>>()
    );
    assert_eq!(owned[0].file_path, "src/lib.rs");
}
