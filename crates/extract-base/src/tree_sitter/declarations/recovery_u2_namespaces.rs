// codechi:test rit
//! Recovery U2, namespaces: the pinned C++ namespace_definition mints no node and prefixes the qualified names of its
//! body (`N::S`); the pinned C# block namespace mints a namespace node named by `extractPackage` and scopes only its
//! body. Both restore the enclosing scope afterwards; each restore is asserted beside the scope it restores, since a
//! walker that never opens the scope restores it trivially.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, node_named};
use crate::tree_sitter::LanguageHooks;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// Test-only C# package hook, as the pinned csharp.ts:89-94 names a namespace: its `name` field, else the first
/// qualified name or identifier child. The pinned block-namespace branch runs only when this hook names one.
struct CsharpPackage;
impl LanguageHooks for CsharpPackage {
    fn extract_package(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let mut cursor = node.walk();
        let name = node.child_by_field_name("name").or_else(|| {
            node.named_children(&mut cursor)
                .find(|c| matches!(c.kind(), "qualified_name" | "identifier"))
        })?;
        Some(source.node_text(name).to_string())
    }
}

fn cpp_classes() -> Native {
    let mut native = Native::new("cpp", Language::Cpp);
    native.classes = &["class_specifier"];
    native
}

fn csharp_classes() -> Native {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.hooks = Box::new(CsharpPackage);
    native
}

fn qualified<'a>(result: &'a ExtractionResult, name: &str) -> Option<&'a str> {
    node_named(result, name).map(|n| n.qualified_name.as_str())
}

// Expected (tree-sitter.ts:1617-1629, 2205-2225): the pinned C++ namespace pushes its name as a prefix, so the class
// is `N::S`.
#[test]
fn recovery_u2_a_cpp_namespace_prefixes_the_qualified_names_of_its_body() {
    let result = extract_checked("src/test.cpp", "namespace N { class S {}; }", &cpp_classes());
    assert_eq!(qualified(&result, "S"), Some("N::S"));
}

// Expected (tree-sitter.ts:1626): the prefix is popped after the body, so `T` after it is `T` while `S` inside is
// `N::S`. Asserted as a pair: without the prefix the restore is never exercised.
#[test]
fn recovery_u2_a_cpp_namespace_scope_is_restored_after_its_body() {
    let result = extract_checked(
        "src/test.cpp",
        "namespace N { class S {}; } class T {};",
        &cpp_classes(),
    );
    assert_eq!((qualified(&result, "S"), qualified(&result, "T")), (Some("N::S"), Some("T")));
}

// Expected (tree-sitter.ts:1638-1655): the pinned C# block namespace creates a namespace node named by the package
// hook.
#[test]
fn recovery_u2_a_csharp_block_namespace_is_a_namespace_node() {
    let result = extract_checked("src/test.cs", "namespace A { class X {} }", &csharp_classes());
    assert_eq!(kinds_named(&result, "A"), [NodeKind::Namespace]);
}

// Expected (tree-sitter.ts:1646-1651, 2205-2225): the namespace is on the scope while its body is walked, so the class
// is `A::X`.
#[test]
fn recovery_u2_a_csharp_class_in_a_block_namespace_is_qualified_by_it() {
    let result = extract_checked("src/test.cs", "namespace A { class X {} }", &csharp_classes());
    assert_eq!(qualified(&result, "X"), Some("A::X"));
}

// Expected (tree-sitter.ts:1652-1653): the namespace scopes only its own body, so a top-level class after it is `Y`
// while `X` inside is `A::X`. Asserted as a pair, as for C++.
#[test]
fn recovery_u2_a_csharp_block_namespace_scope_is_restored_after_its_body() {
    let result = extract_checked(
        "src/test.cs",
        "namespace A { class X {} } class Y {}",
        &csharp_classes(),
    );
    assert_eq!((qualified(&result, "X"), qualified(&result, "Y")), (Some("A::X"), Some("Y")));
}

// Expected (tree-sitter.ts:1641-1645): a namespace written inside another takes the outer one's place, named
// `Outer.Inner`, so its class is `Outer.Inner::X`.
#[test]
fn recovery_u2_a_nested_csharp_block_namespace_is_named_with_its_outer_one() {
    let result = extract_checked(
        "src/test.cs",
        "namespace Outer { namespace Inner { class X {} } }",
        &csharp_classes(),
    );
    assert_eq!(kinds_named(&result, "Outer.Inner"), [NodeKind::Namespace]);
    assert_eq!(qualified(&result, "X"), Some("Outer.Inner::X"));
}
