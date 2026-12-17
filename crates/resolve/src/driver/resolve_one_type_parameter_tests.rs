// codechi:test rit
//! `resolve_one` applies the type-parameter gate to what the strategies found.

use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// `T` is a class in one file, and `wrap<T>` (or a plain `wrap`) refers to `T` in another.
fn project(wrap_head: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("t.ts", "export class T {}\n");
    ctx.add_file("w.ts", &format!("{wrap_head}\n"));
    let mut class = node(
        "T",
        NodeKind::Class,
        "T",
        "t.ts::T",
        "t.ts",
        Language::Typescript,
        1,
    );
    class.end_line = 1;
    let mut wrap = node(
        "wrap",
        NodeKind::Function,
        "wrap",
        "w.ts::wrap",
        "w.ts",
        Language::Typescript,
        1,
    );
    wrap.end_line = 1;
    ctx.add_node(class);
    ctx.add_node(wrap);
    ctx
}

fn type_ref() -> ::resolve_base::types::UnresolvedRef {
    uref(
        "wrap",
        "T",
        ReferenceKind::Edge(EdgeKind::References),
        "w.ts",
        Language::Typescript,
        1,
    )
}

#[test]
fn a_type_reference_to_a_parameter_resolves_to_nothing() {
    let ctx = project("export function wrap<T>(x: T): T { return x; }");
    let resolver = ReferenceResolver::new(&ctx);
    assert!(resolver.resolve_one(&type_ref()).is_none());
}

#[test]
fn without_the_parameter_the_same_name_resolves_to_the_class() {
    let ctx = project("export function wrap(x: T): T { return x; }");
    let resolver = ReferenceResolver::new(&ctx);
    let resolved = resolver
        .resolve_one(&type_ref())
        .expect("resolves to the class");
    assert_eq!(resolved.target_node_id, "T");
}

#[test]
fn clearing_the_caches_keeps_the_answer() {
    let ctx = project("export function wrap<T>(x: T): T { return x; }");
    let mut resolver = ReferenceResolver::new(&ctx);
    assert!(resolver.resolve_one(&type_ref()).is_none());
    resolver.clear_caches();
    assert!(resolver.resolve_one(&type_ref()).is_none());
}
