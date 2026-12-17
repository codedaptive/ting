//! A type parameter is not a project symbol that shares its name: the fork's `type-parameter-refs.test.ts` for the
//! languages ported so far (Java, TypeScript, Dart), and the same reading for Swift, Rust, Go and C++ heads.
//!
//! Skipped, with the reason: the Scala case (`def zipWith[A, B, C]`, a def's value parameters, another type's member
//! in scope) tests the fork's Scala gates, which come with resolve-jvm.

use resolve_base_generics::{gate_type_parameter, TypeParameterMemo};
use resolve_context_memory::MemoryContext;
use shared_model::fixtures::node;
use resolve_base_model::test_support::uref;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

/// A project of one file, with `declarations` as its nodes.
fn project(path: &str, text: &str, declarations: Vec<Node>) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(path, text);
    for d in declarations {
        ctx.add_node(d);
    }
    ctx
}

/// A declaration over lines `start..=end`.
fn decl(kind: NodeKind, name: &str, path: &str, lang: Language, start: u32, end: u32) -> Node {
    let mut n = node(
        &format!("{name}@{start}"),
        kind,
        name,
        name,
        path,
        lang,
        start,
    );
    n.end_line = end;
    n
}

/// Whether the gate keeps a reference to `name` (a `kind` reference at `line`) that resolved to a project symbol.
fn kept(
    ctx: &MemoryContext,
    path: &str,
    lang: Language,
    kind: EdgeKind,
    name: &str,
    line: u32,
) -> bool {
    let r = uref("from", name, ReferenceKind::Edge(kind), path, lang, line);
    let resolved = ResolvedRef::new(&r, "elsewhere", 0.8, ResolvedBy::ExactMatch);
    gate_type_parameter(Some(resolved), &r, ctx, &TypeParameterMemo::default()).is_some()
}

fn kept_type(ctx: &MemoryContext, path: &str, lang: Language, name: &str, line: u32) -> bool {
    kept(ctx, path, lang, EdgeKind::References, name, line)
}

#[test]
fn nothing_resolved_stays_nothing() {
    let ctx = MemoryContext::default();
    let r = uref(
        "f",
        "T",
        ReferenceKind::Edge(EdgeKind::References),
        "a.java",
        Language::Java,
        1,
    );
    assert!(gate_type_parameter(None, &r, &ctx, &TypeParameterMemo::default()).is_none());
}

#[test]
fn java_declared_before_the_name_and_arguments_are_not_parameters() {
    let text = "package app;\nimport java.util.List;\nimport java.util.Map;\npublic class Util {\n  public static <T extends Comparable<T>> T max(List<T> xs) { return null; }\n  public static Map<String, Foo> index(List<Foo> xs) { return null; }\n}\n";
    let ds = vec![
        decl(NodeKind::Class, "Util", "Util.java", Language::Java, 4, 7),
        decl(NodeKind::Method, "max", "Util.java", Language::Java, 5, 5),
        decl(NodeKind::Method, "index", "Util.java", Language::Java, 6, 6),
    ];
    let ctx = project("Util.java", text, ds);
    assert!(!kept_type(&ctx, "Util.java", Language::Java, "T", 5));
    // `Map<String, Foo>` names Foo: it is an argument, not a parameter.
    assert!(kept_type(&ctx, "Util.java", Language::Java, "Foo", 6));
}

#[test]
fn typescript_declared_after_the_name() {
    let text = "export class T {}\nexport function wrap<T>(x: T): T { return x; }\n";
    let ds = vec![decl(
        NodeKind::Function,
        "wrap",
        "wrap.ts",
        Language::Typescript,
        2,
        2,
    )];
    let ctx = project("wrap.ts", text, ds);
    assert!(!kept_type(&ctx, "wrap.ts", Language::Typescript, "T", 2));
}

#[test]
fn dart_declared_after_the_name() {
    let text = "const T = 1;\nT first<T>(List<T> xs) => xs.first;\n";
    let ds = vec![decl(
        NodeKind::Function,
        "first",
        "first.dart",
        Language::Dart,
        2,
        2,
    )];
    let ctx = project("first.dart", text, ds);
    assert!(!kept_type(&ctx, "first.dart", Language::Dart, "T", 2));
}

mod languages;
mod limits;
