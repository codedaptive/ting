// codechi:test rit
//! `extract_body_calls` through native extractions of function bodies (f2b04c92 tree-sitter.ts:7499-7529).

use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// The references of `kind` owned by the single node named `owner`.
fn owned<'a>(result: &'a ExtractionResult, owner: &str, kind: EdgeKind) -> Vec<&'a str> {
    let ids: Vec<&str> = result.nodes.iter().filter(|n| n.name == owner).map(|n| n.id.as_str()).collect();
    assert_eq!(ids.len(), 1, "{owner} must be extracted once: {:?}", result.nodes);
    result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == ids[0] && r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| r.reference_name.as_str())
        .collect()
}

// Pinned (tree-sitter.ts:7499-7506): a call type is a call and a construction an instantiation.
#[test]
fn calls_and_constructions_are_linked() {
    let native = Native { functions: &["function_declaration"], ..Native::bound("typescript", Language::Typescript) };
    let result = extract_tree_sitter("src/probe.ts", "function f() {\n  g();\n  new Foo();\n}\n", &native);
    assert_eq!(owned(&result, "f", EdgeKind::Calls), ["g"]);
    assert_eq!(owned(&result, "f", EdgeKind::Instantiates), ["Foo"]);
}

// Pinned (tree-sitter.ts:7507-7514): a construction's anonymous class body is extracted as a class that walks its own
// body, so its calls are not the enclosing method's.
#[test]
fn anonymous_class_body_is_consumed() {
    let native = Native {
        classes: &["class_declaration"],
        methods: &["method_declaration"],
        calls: &["method_invocation"],
        ..Native::bound("java", Language::Java)
    };
    let source = "class K {\n  void m() {\n    Runnable r = new Runnable() { public void run() { g(); } };\n  }\n}\n";
    let result = extract_tree_sitter("src/K.java", source, &native);
    assert_eq!(owned(&result, "m", EdgeKind::Instantiates), ["Runnable"]);
    assert_eq!(owned(&result, "m", EdgeKind::Calls), Vec::<&str>::new());
    assert_eq!(owned(&result, "run", EdgeKind::Calls), ["g"]);
}

/// Kotlin's grammar gives a function body no field name, so the body is its `function_body` child.
struct KotlinBody;
impl LanguageHooks for KotlinBody {
    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        let mut cursor = node.walk();
        let body = node.named_children(&mut cursor).find(|n| n.kind() == "function_body");
        body
    }
}

// Pinned (tree-sitter.ts:7515-7516): a Kotlin infix expression in a body is a call of its infix function.
#[test]
fn kotlin_infix_expression_is_a_call() {
    let native = Native {
        functions: &["function_declaration"],
        hooks: Box::new(KotlinBody),
        ..Native::bound("kotlin", Language::Kotlin)
    };
    let result = extract_tree_sitter("src/probe.kt", "fun f() {\n    a to b\n}\n", &native);
    assert_eq!(owned(&result, "f", EdgeKind::Calls), ["a.to"]);
}

/// A language hook that reads a Rust macro invocation as a bare call of the macro.
struct MacroCalls;
impl LanguageHooks for MacroCalls {
    fn bare_call(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        if node.kind() != "macro_invocation" {
            return None;
        }
        Some(source.node_text(node.named_child(0)?).to_string())
    }
}

// Pinned (tree-sitter.ts:7517-7531): a node the language's bare-call hook names is a call, at the node.
#[test]
fn bare_call_hook_names_a_call() {
    let native = Native {
        functions: &["function_item"],
        hooks: Box::new(MacroCalls),
        ..Native::bound("rust", Language::Rust)
    };
    let result = extract_tree_sitter("src/probe.rs", "fn f() {\n    log!(1);\n}\n", &native);
    assert_eq!(owned(&result, "f", EdgeKind::Calls), ["log"]);
}

// 4fdda779 tree-sitter.ts:7669: a VB.NET `New Foo(1)` in a body instantiates Foo; `New Byte(3)` and a
// brace-initialized `New Bar(2) {}` are arrays.
#[test]
fn zut_vbnet_constructor_shaped_array_creation_instantiates() {
    let source = "Class D\n    Sub M()\n        Dim a = New Foo(1)\n        Dim b = New Byte(3)\n        Dim c = New Bar(2) {}\n    End Sub\nEnd Class\n";
    let result = crate::tree_sitter::vbnet_test_support::extract_vbnet(source);
    assert_eq!(owned(&result, "M", EdgeKind::Instantiates), ["Foo"]);
}
