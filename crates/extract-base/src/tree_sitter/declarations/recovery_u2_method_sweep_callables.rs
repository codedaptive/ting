// codechi:test zit
//! Recovery U2, method sweep: decisions of the pinned extractFunction (f2b04c92 tree-sitter.ts:2293-2412),
//! extractMethod (2763-2874) and createNode (2050-2122) that no earlier test asserts: a misparsed method inside a
//! class, a method mapping outside any class, a top-level method's export flag, a receiver naming no type, an
//! object-literal method's parameter defaults, and a body that lies beyond its declaration.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, node_named, refs_from};
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::MetadataHooks;
use crate::tree_sitter::WalkerOptions;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

struct Exported;
impl MetadataHooks for Exported {
    fn is_exported(&self, _node: Node, _source: &WalkSource<'_>) -> Option<bool> {
        Some(true)
    }
}

struct MisparsedM;
impl LanguageHooks for MisparsedM {
    fn misparsed_function(&self, name: &str, _node: Node, _source: &WalkSource<'_>) -> bool {
        name == "m"
    }
}

/// A receiver for `go` alone, so the declaration named like the receiver stays a plain function.
struct GoOnOwner;
impl LanguageHooks for GoOnOwner {
    fn receiver_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let name = node.child_by_field_name("name")?;
        (source.node_text(name) == "go").then(|| "Owner".to_string())
    }
}

/// Dart writes a function's body as the next sibling of its signature (languages/dart.ts resolveBody).
struct DartSiblingBody;
impl LanguageHooks for DartSiblingBody {
    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        (node.kind() == "function_signature")
            .then(|| node.next_named_sibling())
            .flatten()
            .filter(|n| n.kind() == "function_body")
    }
}

// Guard (tree-sitter.ts:2794-2800): a misparsed method inside a class mints no node, and its body is walked with the
// class on the stack, so the body's call is the class's.
#[test]
fn guard_recovery_u2_a_misparsed_method_in_a_class_keeps_its_calls_on_the_class() {
    let mut native = Native::new("python", Language::Python);
    native.classes = &["class_definition"];
    native.functions = &["function_definition"];
    native.methods = &["function_definition"];
    native.calls = &["call"];
    native.hooks = Box::new(MisparsedM);
    let result = extract_checked("src/test.py", "class A:\n    def m(self):\n        g()\n", &native);
    assert!(kinds_named(&result, "m").is_empty());
    assert_eq!(refs_from(&result, "A", EdgeKind::Calls), ["g"]);
}

// Guard (tree-sitter.ts:2773-2788): a method-only mapping outside a class, with no receiver and no top-level methods,
// is extracted as a function.
#[test]
fn guard_recovery_u2_a_method_mapping_outside_a_class_is_a_function() {
    let mut native = Native::new("rust", Language::Rust);
    native.methods = &["function_item"];
    let result = extract_checked("src/test.rs", "fn go() {}", &native);
    assert_eq!(kinds_named(&result, "go"), [NodeKind::Function]);
}

// Guard (tree-sitter.ts:2812-2820): a top-level method (methods_are_top_level) takes the export flag a function
// would.
#[test]
fn guard_recovery_u2_a_top_level_method_takes_the_export_flag() {
    let mut native = Native::new("rust", Language::Rust);
    native.methods = &["function_item"];
    native.walker_options = || WalkerOptions {
        methods_are_top_level: true,
        ..Default::default()
    };
    native.metadata = Box::new(Exported);
    let result = extract_checked("src/test.rs", "fn go() {}", &native);
    assert_eq!(node_named(&result, "go").map(|n| (n.kind, n.is_exported)), Some((NodeKind::Method, Some(true))));
}

// Guard (tree-sitter.ts:2840-2854): the owner a receiver names must be a struct, union, class, enum or trait; a
// function of that name is not one, so the method is contained by the file alone.
#[test]
fn guard_recovery_u2_a_receiver_naming_a_function_adds_no_owner_containment() {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    native.hooks = Box::new(GoOnOwner);
    let result = extract_checked("src/test.rs", "fn Owner() {} fn go() {}", &native);
    let go = node_named(&result, "go").expect("go");
    assert_eq!(go.kind, NodeKind::Method);
    let owners = result.edges.iter().filter(|e| e.kind == EdgeKind::Contains && e.target == go.id).count();
    assert_eq!(owners, 1);
}

// Guard (tree-sitter.ts:2777-2783, 2414-2420): a method in an object literal outside a class mints no node, and both
// its parameter default and its body are walked under the enclosing function.
#[test]
fn guard_recovery_u2_an_object_literal_method_default_is_walked_under_the_enclosing_function() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.functions = &["function_declaration"];
    native.methods = &["method_definition"];
    let result = extract_checked(
        "src/test.ts",
        "function outer() { consume({ go(x = prep()) { target(); } }); }",
        &native,
    );
    assert!(kinds_named(&result, "go").is_empty());
    assert_eq!(refs_from(&result, "outer", EdgeKind::Calls), ["consume", "prep", "target"]);
}

// Guard (tree-sitter.ts:2073-2079): a function whose resolved body lies past its own node (a Dart signature and its
// sibling body) ends where the body ends.
#[test]
fn guard_recovery_u2_a_function_ends_where_its_sibling_body_ends() {
    let native = Native {
        functions: &["function_signature"],
        calls: &[],
        hooks: Box::new(DartSiblingBody),
        ..Native::bound("dart", Language::Dart)
    };
    let result = extract_checked("src/test.dart", "void f(y) {\n  g();\n}\n", &native);
    assert_eq!(node_named(&result, "f").map(|n| (n.start_line, n.end_line)), Some((1, 3)));
}
