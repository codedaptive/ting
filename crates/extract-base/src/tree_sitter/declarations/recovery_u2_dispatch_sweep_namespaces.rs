// codechi:test rit
//! Recovery U2, dispatch sweep: the gates of the pinned namespace rungs (f2b04c92 tree-sitter.ts:1617-1656) that
//! recovery_u2_namespaces.rs does not reach. An anonymous C++ namespace, a PHP `namespace_definition` (the C++ rung is
//! gated on the language) and a C# block namespace the package hook does not name all fall through to the generic
//! walk, so their contents are qualified as written and no namespace node is minted.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, node_named};
use ::shared::Language;

fn qualified<'a>(result: &'a ::shared::ExtractionResult, name: &str) -> Option<&'a str> {
    node_named(result, name).map(|n| n.qualified_name.as_str())
}

// Guard (tree-sitter.ts:1617-1620, 1630): an anonymous C++ namespace pushes no prefix; its class stays bare.
#[test]
fn guard_recovery_u2_an_anonymous_cpp_namespace_leaves_its_contents_bare() {
    let mut native = Native::new("cpp", Language::Cpp);
    native.classes = &["class_specifier"];
    let result = extract_checked("src/test.cpp", "namespace { class K {}; }", &native);
    assert_eq!(qualified(&result, "K"), Some("K"));
}

// Guard (tree-sitter.ts:1617): the namespace prefix rung is C++ only, so a PHP namespace block prefixes nothing.
#[test]
fn guard_recovery_u2_a_php_namespace_definition_takes_no_cpp_prefix() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    let result = extract_checked("src/test.php", "<?php namespace App { class X {} }", &native);
    assert_eq!(qualified(&result, "X"), Some("X"));
}

// Guard (tree-sitter.ts:1638-1640): without a package hook naming it, a C# block namespace is no namespace node.
#[test]
fn guard_recovery_u2_an_unnamed_csharp_block_namespace_mints_no_namespace() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    let result = extract_checked("src/test.cs", "namespace A { class X {} }", &native);
    assert!(kinds_named(&result, "A").is_empty());
}
