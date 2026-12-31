// codechi:test rit
//! Sibling unit tests of `rust_binding_type`: a binding's type comes from its annotation, else its initializer, else its
//! pattern (a `for` pattern takes the iterated element). A binding whose initializer has no type evidence has none.

use super::rust_binding_type::rust_binding_type;
use crate::rust::scope::rust_scopes_of;
use crate::rust::scopes::rust_binding_at;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Inner;\npub struct Thing;\nfn f(x: Inner, v: Vec<Inner>) {\n    let a: Thing = x;\n    let b = x;\n    let w = mystery();\n    for i in v {\n        let _c = i;\n    }\n}\n";

fn at(needle: &str) -> usize {
    SRC.find(needle).expect("the site is written")
}

fn reference() -> UnresolvedRef {
    source_ref(
        SRC,
        "let b",
        "x",
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::References),
    )
}

/// The type of the binding `name` in scope at `site`, the way a receiver rule reads it.
fn type_of(name: &str, site: &str) -> Option<String> {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    let (binding, _) = rust_binding_at(&scopes, name, at(site)).expect("the binding is in scope");
    rust_binding_type(binding, &scopes, &reference(), cx, 0).map(|w| w.text)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_annotated_let_is_its_written_annotation() {
    assert_eq!(type_of("a", "let b").as_deref(), Some("Thing"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_unannotated_let_is_its_initializers_type() {
    assert_eq!(type_of("b", "let w").as_deref(), Some("Inner"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_for_pattern_is_the_iterated_element() {
    assert_eq!(type_of("i", "let _c").as_deref(), Some("Inner"));
}

/// Enhanced control: an initializer that is a call to nothing the project declares gives the binding no type.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_initializer_with_no_type_evidence_gives_no_type() {
    assert_eq!(type_of("w", "for i"), None);
}
