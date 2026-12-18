// codechi:test rit
//! Sibling unit tests of `rust_self_type`: the type `Self` names at a site, read from the impl or trait that holds it. An
//! inherent impl names its type, a trait impl names its type and its trait, and a trait body names the trait itself. A site
//! in no impl or trait names nothing.

use super::rust_self_type::rust_self_type;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Thing;\nimpl Thing {\n    pub fn run(&self) {}\n}\npub trait Shape {\n    fn area(&self) -> u8;\n}\nimpl Shape for Thing {\n    fn area(&self) -> u8 {\n        1\n    }\n}\nfn free() {}\n";

/// `rust_self_type` at the first `text` of `SRC`, the reference's line.
fn self_at(text: &str) -> Option<(String, Vec<String>, Option<String>, bool)> {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let r = source_ref(
        SRC,
        text,
        "Self",
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::References),
    );
    rust_self_type(&r, cx)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_inherent_impl_names_its_own_type() {
    assert_eq!(
        self_at("pub fn run"),
        Some(("Thing".to_string(), vec![], None, false))
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_trait_impl_names_its_type_and_its_trait() {
    assert_eq!(
        self_at("fn area(&self) -> u8 {\n        1"),
        Some((
            "Thing".to_string(),
            vec![],
            Some("Shape".to_string()),
            false
        ))
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_trait_body_names_the_trait_itself() {
    assert_eq!(
        self_at("fn area(&self) -> u8;"),
        Some(("Shape".to_string(), vec![], None, true))
    );
}

/// Enhanced control (no impl or trait above the site): the fork's `rustImplLineAt` looks back for the nearest `impl` or
/// `trait` header, so a site with none above it names nothing. A function after an impl block still looks back to that
/// block's header (fork and tessera alike), so this fixture puts the free function first.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_site_with_no_impl_or_trait_above_it_names_nothing() {
    let src = "fn free() {}\npub struct Thing;\nimpl Thing {\n    pub fn run(&self) {}\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let r = source_ref(
        src,
        "fn free()",
        "Self",
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::References),
    );
    assert!(rust_self_type(&r, cx).is_none());
}
