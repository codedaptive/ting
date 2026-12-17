// codechi:test zit
//! Recovery U2, qualified names: a method with a receiver is `Receiver::name` (pinned composeReceiverQualifiedName with
//! no namespace prefix), and a type whose declaration writes its scope is `Scope::name` (pinned writtenScope). Both are
//! guards on covered behaviour. The receiver composed with a C++ namespace prefix at its anchor is a RED case.

use super::native_fixture::Native;
use super::observe::{extract_checked, node_named};
use crate::tree_sitter::LanguageHooks;
use ::shared::Language;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

struct Receiver;
impl LanguageHooks for Receiver {
    fn receiver_type(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        Some("Owner".into())
    }
}

struct WrittenScope;
impl LanguageHooks for WrittenScope {
    fn class_scope(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        Some("Outer".into())
    }
}

// Guard, covered: a method with a receiver is qualified by the receiver's type.
#[test]
fn recovery_u2_a_receiver_method_is_qualified_by_the_receiver_type() {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    native.hooks = Box::new(Receiver);
    let result = extract_checked("src/test.rs", "fn go() {}", &native);
    assert_eq!(
        node_named(&result, "go").map(|n| n.qualified_name.as_str()),
        Some("Owner::go")
    );
}

// Guard, covered: a struct whose declaration writes its scope is qualified by that scope.
#[test]
fn recovery_u2_a_type_with_a_written_scope_is_qualified_by_it() {
    let mut native = Native::new("rust", Language::Rust);
    native.structs = &["struct_item"];
    native.hooks = Box::new(WrittenScope);
    let result = extract_checked("src/test.rs", "struct Nested {}", &native);
    assert_eq!(
        node_named(&result, "Nested").map(|n| n.qualified_name.as_str()),
        Some("Outer::Nested")
    );
}

/// Test-only out-of-line C++ method hooks: the declaration is named `f` and receives `sim::M`, as the pinned C++
/// resolveName and getReceiverType read `void sim::M::f()`-style receivers written inside a namespace.
struct OutOfLine;
impl LanguageHooks for OutOfLine {
    fn resolve_name(&self, node: Node, _source: &WalkSource<'_>) -> Option<String> {
        (node.kind() == "function_definition").then(|| "f".into())
    }
    fn receiver_type(&self, node: Node, _source: &WalkSource<'_>) -> Option<String> {
        (node.kind() == "function_definition").then(|| "sim::M".into())
    }
}

// Expected (tree-sitter.ts:2181-2188, 1617-1629, 2763-2805): a receiver is anchored at the first namespace-prefix
// segment it names, so `sim::M` inside `a::sim` takes only `a` from the prefix: `a::sim::M::f`, not
// `a::sim::sim::M::f`.
#[test]
fn recovery_u2_a_receiver_is_composed_with_the_namespace_prefix_at_its_anchor() {
    let mut native = Native::new("cpp", Language::Cpp);
    native.functions = &["function_definition"];
    native.hooks = Box::new(OutOfLine);
    let result = extract_checked("src/test.cpp", "namespace a { namespace sim { void M::f() {} } }", &native);
    assert_eq!(
        node_named(&result, "f").map(|n| n.qualified_name.as_str()),
        Some("a::sim::M::f")
    );
}
