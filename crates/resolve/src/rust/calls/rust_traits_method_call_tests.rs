// codechi:test rit
//! Sibling unit tests of `rust_traits_method_call`: a method on a trait object or bound names the trait's declaration. A trait
//! the project does not declare is outside (no answer at all), and a method no listed trait declares is an authoritative
//! absence. A method two listed traits both declare is ambiguous.

use super::rust_traits_method_call::rust_traits_method_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::rust::types::RustWrittenType;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::ReferenceKind;

/// Line 2 is `Shape`'s declaration of `area`; line 6 is `Thing`'s impl; `f` is the caller on line 10.
const ONE: &str = "pub trait Shape {\n    fn area(&self) -> u8;\n}\npub struct Thing;\nimpl Shape for Thing {\n    fn area(&self) -> u8 {\n        1\n    }\n}\nfn f(s: &dyn Shape) {\n    let _last = 0;\n}\n";

const TWO: &str = "pub trait Shape {\n    fn area(&self) -> u8;\n}\npub trait Wide {\n    fn area(&self) -> u8;\n}\nfn f(s: &dyn Shape) {\n    let _last = 0;\n}\n";

fn written() -> RustWrittenType {
    RustWrittenType {
        text: "&dyn Shape".into(),
        file: "src/lib.rs".into(),
        at: 0,
        ..Default::default()
    }
}

fn named(ctx: &MemoryContext, name: &str) -> Node {
    ctx.get_nodes_in_file("src/lib.rs")
        .into_iter()
        .find(|n| n.name == name)
        .unwrap_or_else(|| panic!("no {name}"))
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_method_of_a_listed_trait_names_the_trait_declaration() {
    let ctx = rust_project(&[("src/lib.rs", ONE)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let decl = ctx
        .get_nodes_in_file("src/lib.rs")
        .into_iter()
        .find(|n| n.name == "area" && n.start_line == 2)
        .expect("the trait's declaration");
    let from = named(&ctx, "f");
    let r = source_ref(
        ONE,
        "let _last",
        "area",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let found = rust_traits_method_call(&["Shape".into()], &written(), "area", &r, cx)
        .flatten()
        .expect("the trait's method");
    assert_eq!(found.target_node_id, decl.id);
}

/// Enhanced control (outside trait): a trait the project does not declare gives no answer at all, not an absent one.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_trait_the_project_does_not_declare_gives_no_answer() {
    let ctx = rust_project(&[("src/lib.rs", ONE)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = named(&ctx, "f");
    let r = source_ref(
        ONE,
        "let _last",
        "area",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(rust_traits_method_call(&["Display".into()], &written(), "area", &r, cx).is_none());
}

/// Enhanced control (no such method): a declared trait without the method is an authoritative no-target.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_method_no_listed_trait_declares_is_an_authoritative_absence() {
    let ctx = rust_project(&[("src/lib.rs", ONE)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = named(&ctx, "f");
    let r = source_ref(
        ONE,
        "let _last",
        "missing",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(matches!(
        rust_traits_method_call(&["Shape".into()], &written(), "missing", &r, cx),
        Some(None)
    ));
}

/// Enhanced control (two traits): two listed traits declare `area`, so neither declaration is the answer.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_method_two_listed_traits_both_declare_is_ambiguous() {
    let ctx = rust_project(&[("src/lib.rs", TWO)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = named(&ctx, "f");
    let r = source_ref(
        TWO,
        "let _last",
        "area",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let traits = ["Shape".to_string(), "Wide".to_string()];
    assert!(matches!(
        rust_traits_method_call(&traits, &written(), "area", &r, cx),
        Some(None)
    ));
}
