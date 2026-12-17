// codechi:test rit
//! `visit_namespace`: named C++ namespace blocks prefix their body, C# block namespaces scope only their own body
//! (f2b04c92 tree-sitter.ts:1617-1656). Each fixture is checked to parse cleanly as its own grammar.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::test_context::with_context;
use crate::tree_sitter::test_support::Config;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::LanguageExtractor;
use crate::tree_sitter::LanguageHooks;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// Test-only C# package hook naming a namespace by its `name` field, as csharp.ts:89-94 does.
struct CsharpPackage;
impl LanguageHooks for CsharpPackage {
    fn extract_package(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        node.child_by_field_name("name").map(|n| source.node_text(n).to_string())
    }
}

fn extract(path: &str, source: &str, native: &Native) -> ExtractionResult {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&native.grammar()).expect("grammar");
    assert!(!parser.parse(source, None).expect("tree").root_node().has_error(), "fixture parse: {source}");
    extract_tree_sitter(path, source, native)
}

fn cpp(source: &str) -> ExtractionResult {
    let mut native = Native::new("cpp", Language::Cpp);
    native.classes = &["class_specifier"];
    extract("src/test.cpp", source, &native)
}

fn csharp(source: &str, named: bool) -> ExtractionResult {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    if named {
        native.hooks = Box::new(CsharpPackage);
    }
    extract("src/test.cs", source, &native)
}

fn qualified<'a>(result: &'a ExtractionResult, name: &str) -> Option<&'a str> {
    result.nodes.iter().find(|n| n.name == name).map(|n| n.qualified_name.as_str())
}

fn kinds(result: &ExtractionResult, name: &str) -> Vec<NodeKind> {
    result.nodes.iter().filter(|n| n.name == name).map(|n| n.kind).collect()
}

// tree-sitter.ts:1617, 1638: neither rung claims a node of another language; nothing is minted.
#[test]
fn another_languages_node_is_not_a_namespace() {
    let (claimed, count) = with_context("mod m {}", &Config::default(), |ctx, root| {
        (ctx.visit_namespace(root.named_child(0).unwrap()), ctx.result.nodes.len())
    });
    assert_eq!((claimed, count), (false, 1));
}

// tree-sitter.ts:1617-1629: a named C++ namespace mints no node and prefixes its body.
#[test]
fn a_named_cpp_namespace_prefixes_its_body_without_a_node() {
    let result = cpp("namespace ns { class K {}; }");
    assert_eq!((qualified(&result, "K"), kinds(&result, "ns")), (Some("ns::K"), vec![]));
}

// tree-sitter.ts:1620-1626: nested namespaces stack outermost first and each pops after its body.
#[test]
fn nested_cpp_namespaces_stack_and_pop() {
    let result = cpp("namespace a { namespace b { class K {}; } class L {}; } class M {};");
    assert_eq!(
        [qualified(&result, "K"), qualified(&result, "L"), qualified(&result, "M")],
        [Some("a::b::K"), Some("a::L"), Some("M")]
    );
}

// tree-sitter.ts:1614-1615, 1619-1621: a C++17 nested name prefixes as written.
#[test]
fn a_cpp17_nested_namespace_name_prefixes_as_written() {
    assert_eq!(qualified(&cpp("namespace a::b { class K {}; }"), "K"), Some("a::b::K"));
}

// tree-sitter.ts:1615-1616, 1620: an anonymous namespace is left to the generic walk, its contents bare.
#[test]
fn an_anonymous_cpp_namespace_leaves_its_contents_bare() {
    assert_eq!(qualified(&cpp("namespace { class K {}; }"), "K"), Some("K"));
}

// tree-sitter.ts:1638-1651: a C# block namespace named by the package hook is a namespace scoping its body.
#[test]
fn a_named_csharp_namespace_is_a_namespace_scoping_its_body() {
    let result = csharp("namespace A { class X {} }", true);
    assert_eq!((kinds(&result, "A"), qualified(&result, "X")), (vec![NodeKind::Namespace], Some("A::X")));
}

// tree-sitter.ts:1641-1653: an inner namespace takes the outer's place as `Outer.Inner`, and the outer is back on the
// scope for what follows it.
#[test]
fn an_inner_csharp_namespace_replaces_the_outer_until_it_closes() {
    let result = csharp("namespace A { namespace B { class X {} } class Y {} }", true);
    assert_eq!(
        (kinds(&result, "A.B"), qualified(&result, "X"), qualified(&result, "Y")),
        (vec![NodeKind::Namespace], Some("A.B::X"), Some("A::Y"))
    );
}

// tree-sitter.ts:1639-1640: without a package name the C# rung declines and the body is walked unscoped.
#[test]
fn an_unnamed_csharp_namespace_is_walked_unscoped() {
    let result = csharp("namespace A { class X {} }", false);
    assert_eq!((kinds(&result, "A"), qualified(&result, "X")), (vec![], Some("X")));
}
