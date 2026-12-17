// codechi:test rit
//! A type parameter is not a project symbol that shares its name: the fork's `type-parameter-refs.test.ts` for the
//! languages ported so far (Java, TypeScript, Dart), and the same reading for Swift, Rust, Go and C++ heads.
//!
//! Skipped, with the reason: the Scala case (`def zipWith[A, B, C]`, a def's value parameters, another type's member
//! in scope) tests the fork's Scala gates, which come with resolve-jvm.

use super::{gate_type_parameter, TypeParameterMemo};
use crate::context::MemoryContext;
use crate::test_support::node;
use crate::test_support::uref;
use crate::types::ResolvedBy;
use crate::types::ResolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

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

#[test]
fn swift_struct_and_function_parameters() {
    let text = "struct Stack<Element> {\n    func push(_ e: Element) {}\n    func map<U>(_ f: (Element) -> U) -> [U] { [] }\n}\nfunc free(_ x: Element) {}\n";
    let ds = vec![
        decl(
            NodeKind::Struct,
            "Stack",
            "Stack.swift",
            Language::Swift,
            1,
            4,
        ),
        decl(
            NodeKind::Method,
            "push",
            "Stack.swift",
            Language::Swift,
            2,
            2,
        ),
        decl(
            NodeKind::Method,
            "map",
            "Stack.swift",
            Language::Swift,
            3,
            3,
        ),
        decl(
            NodeKind::Function,
            "free",
            "Stack.swift",
            Language::Swift,
            5,
            5,
        ),
    ];
    let ctx = project("Stack.swift", text, ds);
    let swift = |name: &str, line| kept_type(&ctx, "Stack.swift", Language::Swift, name, line);
    assert!(!swift("Element", 2), "the struct's parameter");
    assert!(!swift("U", 3), "the method's own parameter");
    assert!(
        !swift("Element", 3),
        "the struct's parameter, from a method"
    );
    assert!(
        swift("Element", 5),
        "outside the struct it names a project type"
    );
    assert!(swift("Other", 2), "another name stays");
}

#[test]
fn rust_bounds_and_where_the_parameters_end() {
    let text = "fn largest<T: PartialOrd + Copy>(list: &[T]) -> T { list[0] }\nstruct Wrapper<T: Display, const N: usize> { v: T }\ntrait Shape<Item = u8> { fn area(&self) -> Item; }\n";
    let ds = vec![
        decl(
            NodeKind::Function,
            "largest",
            "lib.rs",
            Language::Rust,
            1,
            1,
        ),
        decl(NodeKind::Struct, "Wrapper", "lib.rs", Language::Rust, 2, 2),
        decl(NodeKind::Trait, "Shape", "lib.rs", Language::Rust, 3, 3),
    ];
    let ctx = project("lib.rs", text, ds);
    let rust = |name: &str, line| kept_type(&ctx, "lib.rs", Language::Rust, name, line);
    assert!(!rust("T", 1));
    assert!(!rust("T", 2));
    assert!(!rust("N", 2), "a const parameter is declared too");
    assert!(!rust("Item", 3), "a defaulted parameter");
    assert!(rust("PartialOrd", 1), "a bound is a type, not a parameter");
    assert!(rust("Display", 2));
}

#[test]
fn go_function_and_method_receiver_parameters() {
    let text = "func Map[K comparable, V any](m map[K]V) []V { return nil }\nfunc (p *Pool[T]) Get() T { return p.v }\nfunc (p *Plain) Take() Item { return p.v }\n";
    let ds = vec![
        decl(NodeKind::Function, "Map", "p.go", Language::Go, 1, 1),
        decl(NodeKind::Method, "Get", "p.go", Language::Go, 2, 2),
        decl(NodeKind::Method, "Take", "p.go", Language::Go, 3, 3),
    ];
    let ctx = project("p.go", text, ds);
    let go = |name: &str, line| kept_type(&ctx, "p.go", Language::Go, name, line);
    assert!(!go("V", 1));
    assert!(!go("K", 1));
    assert!(
        !go("T", 2),
        "a method declares its receiver's parameters again"
    );
    assert!(
        go("Item", 3),
        "a receiver without brackets declares nothing"
    );
}

#[test]
fn cpp_template_head_above_the_declaration() {
    let text =
        "template <typename T, class U = Foo, int N = 0>\nclass Box {\n};\nclass Spec<Foo> {};\n";
    let ds = vec![
        decl(NodeKind::Class, "Box", "b.hpp", Language::Cpp, 2, 3),
        decl(NodeKind::Class, "Spec", "b.hpp", Language::Cpp, 4, 4),
    ];
    let ctx = project("b.hpp", text, ds);
    let cpp = |name: &str, line| kept_type(&ctx, "b.hpp", Language::Cpp, name, line);
    assert!(!cpp("T", 2));
    assert!(!cpp("U", 2));
    assert!(!cpp("N", 2));
    assert!(
        cpp("Foo", 4),
        "a specialization's argument is not a parameter"
    );
}

#[test]
fn a_method_sees_its_classes_parameters() {
    let text = "interface Repository<T> {\n  get(id: string): T;\n}\n";
    let ds = vec![
        decl(
            NodeKind::Interface,
            "Repository",
            "r.ts",
            Language::Typescript,
            1,
            3,
        ),
        decl(NodeKind::Method, "get", "r.ts", Language::Typescript, 2, 2),
    ];
    let ctx = project("r.ts", text, ds);
    assert!(!kept_type(&ctx, "r.ts", Language::Typescript, "T", 2));
}

#[test]
fn only_a_type_reference_to_a_capitalised_name_is_gated() {
    let text = "function wrap<T>(x: T): T { return x; }\n";
    let ctx = project(
        "w.ts",
        text,
        vec![decl(
            NodeKind::Function,
            "wrap",
            "w.ts",
            Language::Typescript,
            1,
            1,
        )],
    );
    let ts = |kind, name: &str, line| kept(&ctx, "w.ts", Language::Typescript, kind, name, line);
    for kind in [
        EdgeKind::References,
        EdgeKind::TypeOf,
        EdgeKind::Returns,
        EdgeKind::Instantiates,
    ] {
        assert!(!ts(kind, "T", 1), "{kind:?}");
    }
    assert!(
        ts(EdgeKind::Calls, "T", 1),
        "a call is not a type reference"
    );
    assert!(
        ts(EdgeKind::References, "t", 1),
        "a lowercase name is not a type parameter's"
    );
    assert!(
        ts(EdgeKind::References, "T", 5),
        "a line outside every declaration"
    );
}

#[test]
fn a_language_without_generics_is_not_gated() {
    let text = "def wrap(x): pass\n";
    let ctx = project(
        "w.py",
        text,
        vec![decl(
            NodeKind::Function,
            "wrap",
            "w.py",
            Language::Python,
            1,
            1,
        )],
    );
    assert!(kept_type(&ctx, "w.py", Language::Python, "T", 1));
}

#[test]
fn a_declaration_head_past_its_end_is_not_read() {
    let text = "fn a() {}\nfn b<T>() {}\n";
    let ctx = project(
        "x.rs",
        text,
        vec![decl(NodeKind::Function, "a", "x.rs", Language::Rust, 1, 1)],
    );
    assert!(kept_type(&ctx, "x.rs", Language::Rust, "T", 1));
}

#[test]
fn an_unreadable_file_gates_nothing() {
    let ctx = MemoryContext::default();
    let mut ctx = ctx;
    ctx.add_node(decl(
        NodeKind::Function,
        "f",
        "gone.rs",
        Language::Rust,
        1,
        1,
    ));
    assert!(kept_type(&ctx, "gone.rs", Language::Rust, "T", 1));
}

#[test]
fn clearing_the_memo_changes_no_answer() {
    let text = "fn f<T>() {}\n";
    let ctx = project(
        "m.rs",
        text,
        vec![decl(NodeKind::Function, "f", "m.rs", Language::Rust, 1, 1)],
    );
    let memo = TypeParameterMemo::default();
    let r = uref(
        "f",
        "T",
        ReferenceKind::Edge(EdgeKind::References),
        "m.rs",
        Language::Rust,
        1,
    );
    let resolved = || {
        Some(ResolvedRef::new(
            &r,
            "elsewhere",
            0.8,
            ResolvedBy::ExactMatch,
        ))
    };
    assert!(gate_type_parameter(resolved(), &r, &ctx, &memo).is_none());
    memo.clear();
    assert!(gate_type_parameter(resolved(), &r, &ctx, &memo).is_none());
}
