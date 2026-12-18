// codechi:test rit
//! Sibling unit tests of `is_rust_path_call_reachable`: a path call through a project type reaches the project's impls, and a
//! path through a dependency's type (`use serde_json::Value as J`) reaches only impls for that type or its trait, never a
//! project impl written for another type.

use super::is_rust_path_call_reachable::is_rust_path_call_reachable;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const CARGO: &str = "[package]\nname = \"app\"\n\n[dependencies]\nserde_json = \"1\"\n";
const LIB: &str = "pub mod caller;\npub struct Thing;\nimpl From<u8> for Thing {\n    fn from(x: u8) -> Thing {\n        Thing\n    }\n}\n";
const CALLER: &str = "use crate::Thing;\nuse serde_json::Value as J;\nfn f() {\n    let _a = Thing::from(1u8);\n    let _b = J::from(2u8);\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_call_through_the_project_type_reaches_its_impl() {
    let ctx = rust_project(&[
        ("Cargo.toml", CARGO),
        ("src/lib.rs", LIB),
        ("src/caller.rs", CALLER),
    ]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let target = declared(&ctx, "src/lib.rs", "from");
    let r = source_ref(
        CALLER,
        "Thing::from(1u8)",
        "Thing::from",
        "from",
        "src/caller.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(is_rust_path_call_reachable(&target, &r, cx));
}

/// Enhanced control (dependency type namesake): `J::from` is `serde_json::Value::from`, so the project's `From<u8> for Thing`
/// impl is not reached through it.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_call_through_a_dependency_type_does_not_reach_a_project_impl_for_another_type() {
    let ctx = rust_project(&[
        ("Cargo.toml", CARGO),
        ("src/lib.rs", LIB),
        ("src/caller.rs", CALLER),
    ]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let target = declared(&ctx, "src/lib.rs", "from");
    let r = source_ref(
        CALLER,
        "J::from(2u8)",
        "J::from",
        "from",
        "src/caller.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(!is_rust_path_call_reachable(&target, &r, cx));
}
