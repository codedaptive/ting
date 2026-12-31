// codechi:test zit
//! `call_result_name` on each language's native parse (f2b04c92 tree-sitter.ts:6172-6237).

use super::call_result_name::call_result_name;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::shared::Language;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

fn calls<'t>(node: Node<'t>, kind: &str, found: &mut Vec<Node<'t>>) {
    if node.kind() == kind {
        found.push(node);
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        calls(child, kind, found);
    }
}

/// The name for `method` called on the inner call of `source`'s first chain: the second call in pre-order.
fn chained(grammar: &str, kind: &str, source: &str, method: &str, language: Language) -> String {
    let mut name = String::new();
    with_syntax(grammar, source, |root| {
        let mut found = Vec::new();
        calls(root, kind, &mut found);
        name = call_result_name(found[1], method, &WalkSource::utf8(source), language);
    });
    name
}

// Pinned (tree-sitter.ts:6229, 6238): Rust re-encodes an associated-function chain, whose inner callee is a path.
#[test]
fn rust_associated_function_chain_keeps_its_inner_callee() {
    let name = chained("rust", "call_expression", "fn f() { Foo::new().bar(); }", "bar", Language::Rust);
    assert_eq!(name, "Foo::new().bar");
}

// Pinned (tree-sitter.ts:6213-6220): the inner call's turbofish is no part of its name.
#[test]
fn rust_inner_turbofish_is_dropped_from_the_chain() {
    let name = chained("rust", "call_expression", "fn f() { Foo::create::<u8>().run(); }", "run", Language::Rust);
    assert_eq!(name, "Foo::create().run");
}

// Pinned (tree-sitter.ts:6222-6229): a Rust instance chain keeps the bare method name.
#[test]
fn rust_instance_chain_keeps_the_bare_method() {
    let name = chained("rust", "call_expression", "fn f() { x.foo().bar(); }", "bar", Language::Rust);
    assert_eq!(name, "bar");
}

// Pinned (tree-sitter.ts:6230): Go re-encodes a bare package-level factory and keeps an instance chain bare.
#[test]
fn go_reencodes_only_a_bare_factory_chain() {
    let source = "package p\nfunc f() { New().Method() }\n";
    assert_eq!(chained("go", "call_expression", source, "Method", Language::Go), "New().Method");
    let source = "package p\nfunc f() { obj.Method().Other() }\n";
    assert_eq!(chained("go", "call_expression", source, "Other", Language::Go), "Other");
}

// Pinned (tree-sitter.ts:6218-6220, 6236): C++ re-encodes any inner callee, writing `->` as `.`.
#[test]
fn cpp_reencodes_any_inner_callee_with_arrows_as_dots() {
    let source = "void f() { p->view().render(); }";
    assert_eq!(chained("cpp", "call_expression", source, "render", Language::Cpp), "p.view().render");
}

// Pinned (tree-sitter.ts:6192-6210): Kotlin re-encodes a chain whose inner callee starts with a capital.
#[test]
fn kotlin_reencodes_only_a_capitalized_chain() {
    let source = "fun f() { Foo.getInstance().bar() }";
    assert_eq!(chained("kotlin", "call_expression", source, "bar", Language::Kotlin), "Foo.getInstance().bar");
    let source = "fun f() { list.filter().map() }";
    assert_eq!(chained("kotlin", "call_expression", source, "map", Language::Kotlin), "map");
}

// Pinned (tree-sitter.ts:6192-6210): Swift reads the inner callee as the call's first named child.
#[test]
fn swift_reencodes_a_capitalized_factory_chain() {
    let source = "func f() { Foo.make().draw() }";
    assert_eq!(chained("swift", "call_expression", source, "draw", Language::Swift), "Foo.make().draw");
}

// Pinned (tree-sitter.ts:6231-6235): Scala re-encodes a companion-factory chain and keeps a lowercase one bare.
#[test]
fn scala_reencodes_only_a_capitalized_chain() {
    let source = "object O { def f = Foo.create().bar() }";
    assert_eq!(chained("scala", "call_expression", source, "bar", Language::Scala), "Foo.create().bar");
    let source = "object O { def f = xs.map().filter() }";
    assert_eq!(chained("scala", "call_expression", source, "filter", Language::Scala), "filter");
}
