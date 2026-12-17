// codechi:test zit
//! `function_call_name` on each language's native call (f2b04c92 tree-sitter.ts:5996-6466).

use super::function_call_name::function_call_name;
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

/// Each `kind` call's name in pre-order, and whether the reference sits on the call itself.
fn names(grammar: &str, language: Language, kind: &str, source: &str) -> Vec<(String, bool)> {
    let mut named = Vec::new();
    with_syntax(grammar, source, |root| {
        let mut found = Vec::new();
        calls(root, kind, &mut found);
        named = found
            .into_iter()
            .map(|call| {
                let (name, at) = function_call_name(call, &WalkSource::utf8(source), language);
                (name, at.id() == call.id())
            })
            .collect();
    });
    named
}

fn on_call(name: &str) -> (String, bool) {
    (name.to_string(), true)
}

// Pinned (tree-sitter.ts:6020-6022, 6435-6436): a Rust turbofish calls the function it wraps, and a path keeps its
// text without the turbofish.
#[test]
fn rust_turbofish_and_path_calls_name_the_function() {
    let source = "fn f() { helper::<u8>(1); Store::with_capacity::<u8>(1); Foo::new(); }";
    let found = names("rust", Language::Rust, "call_expression", source);
    assert_eq!(found, [on_call("helper"), on_call("Store::with_capacity"), on_call("Foo::new")]);
}

// Pinned (tree-sitter.ts:6439-6454): a C# chained factory is `Foo.Create().Bar`; any other receiver keeps the member
// access's text.
#[test]
fn csharp_chained_factory_keeps_its_inner_callee() {
    let source = "class K { void M() { Foo.Create(1).Bar(); svc.Run(); } }";
    let found = names("csharp", Language::Csharp, "invocation_expression", source);
    assert_eq!(found, [on_call("Foo.Create().Bar"), on_call("Foo.Create"), on_call("svc.Run")]);
}

// Pinned (tree-sitter.ts:6033-6069): a C++ explicit operator call is named by the operator path.
#[test]
fn cpp_explicit_operator_call_is_named_by_its_operator() {
    let found = names("cpp", Language::Cpp, "call_expression", "void f() { a.operator+(b); }");
    assert_eq!(found, [on_call("a.operator+")]);
}

// Pinned (tree-sitter.ts:5998, 6464-6466): a callee with no special form is named by its text; Kotlin's callee is the
// call's first named child.
#[test]
fn plain_callee_is_named_by_its_text() {
    assert_eq!(names("c", Language::C, "call_expression", "void f() { printf(\"x\"); }"), [on_call("printf")]);
    assert_eq!(names("kotlin", Language::Kotlin, "call_expression", "fun f() { run() }"), [on_call("run")]);
}
