// codechi:test rit
//! Recovery U1, member bounds: the edges of the pinned property and field extractors (type-search exclusions,
//! target-typed `new` on a property, declarators with no name, and a PHP element recovered with a missing name),
//! asserted through the entry point with each language's own grammar.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, node_named, nodes_named};
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::LanguageExtractor;
use crate::tree_sitter::{parse_source, ParseEncoding};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// Extracts a fixture that is meant to be a recovered parse: the parse must carry an error (here a zero-width
/// MISSING node), so the fixture cannot silently become ordinary syntax. The guard parses in UTF-16, the encoding the
/// walker extracts from. The walker extracts error trees as written.
fn extract_recovered(path: &str, source: &str, native: &Native) -> ExtractionResult {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&LanguageExtractor::grammar(native)).expect("language");
    let (tree, _) = parse_source(&mut parser, source, ParseEncoding::Utf16).expect("tree");
    assert!(tree.root_node().has_error(), "fixture is meant to be a recovered parse: {source}");
    extract_tree_sitter(path, source, native)
}

fn csharp_members() -> Native {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.properties = &["property_declaration"];
    native.fields = &["field_declaration"];
    native
}

fn php_fields() -> Native {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.fields = &["property_declaration"];
    native
}

/// Pinned generic type search (tree-sitter.ts:3117-3127) excludes modifiers, the name, the accessors and the value,
/// but not an `attribute_list`. A C# attribute is the property's first named child, so its text is the type.
#[test]
fn recovery_u1_csharp_property_attribute_list_is_not_excluded_from_the_generic_type_search() {
    let result = extract_checked("src/C.cs", "class C { [Obsolete] public int V { get; } }", &csharp_members());
    assert_eq!(nodes_named(&result, "V"), vec![(NodeKind::Property, Some("[Obsolete] V"))]);
}

/// Pinned property branch (tree-sitter.ts:1778-1787) passes each body with the property's `type` field to
/// `extractTargetTypedNew` (tree-sitter.ts:3178-3190): a target-typed `new()` value instantiates the declared type,
/// from the property, at the value's own position.
#[test]
fn recovery_u1_csharp_property_target_typed_new_instantiates_the_property_type_at_its_value() {
    let source = "class C { public Widget W { get; } = new(); }";
    let result = extract_checked("src/C.cs", source, &csharp_members());
    let owner = node_named(&result, "W").map(|n| n.id.clone()).unwrap_or_default();
    let at = source.find("new()").map_or(0, |i| i as u32);
    let refs: Vec<(&str, u32, u32)> = result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == owner && r.reference_kind == ReferenceKind::Edge(EdgeKind::Instantiates))
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect();
    assert_eq!(refs, [("Widget", 1, at)]);
}

/// Pinned `extractField` type search (tree-sitter.ts:3259-3267) searches the `variable_declaration` wrapper when
/// there is one, so the declaration's attribute and modifiers are never the type.
#[test]
fn recovery_u1_csharp_field_type_is_read_from_its_variable_declaration_past_attributes_and_modifiers() {
    let result = extract_checked("src/C.cs", "class C { [Attr] public static Foo a; }", &csharp_members());
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Field, Some("Foo a"))]);
}

/// Pinned `extractField` (tree-sitter.ts:3272-3274): a C# declarator written as a tuple pattern has no `name` field
/// and no direct `identifier` child, so it is skipped, while the next declaration's named declarator is a field.
#[test]
fn recovery_u1_csharp_tuple_pattern_declarator_has_no_name_and_is_skipped_beside_a_named_field() {
    let result = extract_checked("src/C.cs", "class C { int (a, b); int c; }", &csharp_members());
    assert!(kinds_named(&result, "a").is_empty());
    assert!(kinds_named(&result, "b").is_empty());
    assert_eq!(nodes_named(&result, "c"), vec![(NodeKind::Field, Some("int c"))]);
}

/// Pinned `extractField` (tree-sitter.ts:3259-3276): a declaration whose only named children are declarators has no
/// type, so the field is signed by its name alone. A `let` in a JavaScript class static block, configured as a field,
/// is such a declaration inside a class.
#[test]
fn guard_u1_js_static_block_declaration_as_a_field_is_signed_by_its_name_only() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.classes = &["class_declaration"];
    native.fields = &["lexical_declaration"];
    let result = extract_checked("src/test.js", "class A { static { let x = 1; } }", &native);
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Field, Some("x"))]);
}

/// Pinned PHP branch (tree-sitter.ts:3235-3247): `readonly` and `var` modifiers are excluded from the type search, so
/// a readonly property takes its declared type and a `var` property has no type and is signed `$name`.
#[test]
fn recovery_u1_php_readonly_and_var_modifiers_are_not_the_property_type() {
    let result = extract_checked("src/C.php", "<?php class C { public readonly int $y; var $z; }", &php_fields());
    assert_eq!(nodes_named(&result, "y"), vec![(NodeKind::Field, Some("int $y"))]);
    assert_eq!(nodes_named(&result, "z"), vec![(NodeKind::Field, Some("$z"))]);
}

/// Pinned PHP branch (tree-sitter.ts:3235-3240): the type search excludes the listed modifiers and the elements, but
/// not the `attribute_list`, which is the declaration's first named child, so its text is the type.
#[test]
fn recovery_u1_php_property_attribute_list_is_not_excluded_from_the_type_search() {
    let result = extract_checked("src/C.php", "<?php class C { #[A] public int $w; }", &php_fields());
    assert_eq!(nodes_named(&result, "w"), vec![(NodeKind::Field, Some("#[A] $w"))]);
}

/// Pinned PHP branch (tree-sitter.ts:3243-3247) with a recovered parse: `public int $, $b;` parses the first element's
/// `name` as a zero-width MISSING node, so its name is empty and `createNode` (tree-sitter.ts:2061) refuses it; the
/// sibling element is still a typed field.
#[test]
fn recovery_u1_php_recovered_property_element_with_a_missing_name_mints_nothing_and_its_sibling_does() {
    let result = extract_recovered("src/C.php", "<?php class C { public int $, $b; }", &php_fields());
    assert_eq!(nodes_named(&result, "b"), vec![(NodeKind::Field, Some("int $b"))]);
    assert!(result.nodes.iter().all(|n| !n.name.is_empty()));
}
