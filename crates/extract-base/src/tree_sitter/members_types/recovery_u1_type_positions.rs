// codechi:test rit
//! Recovery U1, type positions and aliases: C#/PHP type-position references and the alias contracts of the pinned
//! extractor, asserted through the entry point with each language's own grammar.

use super::native_fixture::{Native, RustVisibility};
use super::observe::{extract_checked, kinds_named, node_named, nodes_named, refs_from};
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::MetadataHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::Visibility;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// Go aliases resolve to a struct or interface by the kind of their `type` field, as the pin's alias hook does.
struct GoTypeKinds;

impl LanguageHooks for GoTypeKinds {
    fn type_alias_kind(&self, node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        match node.child_by_field_name("type")?.kind() {
            "struct_type" => Some(NodeKind::Struct),
            "interface_type" => Some(NodeKind::Interface),
            _ => None,
        }
    }
}

/// A C typedef of an enum resolves to an enum, as the pin's alias hook does.
struct CTypeKinds;

impl LanguageHooks for CTypeKinds {
    fn type_alias_kind(&self, node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        match node.child_by_field_name("type")?.kind() {
            "enum_specifier" => Some(NodeKind::Enum),
            _ => None,
        }
    }
}

#[test]
fn recovery_u1_csharp_method_type_positions_skip_parameter_names_and_primitives() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.methods = &["method_declaration"];
    native.returns = "returns";
    let result = extract_checked(
        "src/C.cs",
        "class C { Foo Run(Bar b, int n) { return null; } }",
        &native,
    );
    assert_eq!(nodes_named(&result, "Run").len(), 1);
    assert_eq!(refs_from(&result, "Run", EdgeKind::References), ["Bar", "Foo"]);
}

#[test]
fn recovery_u1_csharp_qualified_field_type_references_its_final_segment() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    let result = extract_checked(
        "src/C.cs",
        "class C { System.Text.StringBuilder sb; }",
        &native,
    );
    assert_eq!(refs_from(&result, "sb", EdgeKind::References), ["StringBuilder"]);
}

#[test]
fn recovery_u1_csharp_tuple_field_type_references_each_element_type() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    let result = extract_checked("src/C.cs", "class C { (Foo, int) pair; }", &native);
    assert_eq!(refs_from(&result, "pair", EdgeKind::References), ["Foo"]);
}

#[test]
fn recovery_u1_csharp_primary_constructor_parameter_types_reference_the_type() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    let result = extract_checked("src/C.cs", "class C(Foo f) { }", &native);
    assert_eq!(refs_from(&result, "C", EdgeKind::References), ["Foo"]);
}

#[test]
fn recovery_u1_php_method_parameter_and_return_types_skip_primitives() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.methods = &["method_declaration"];
    let result = extract_checked(
        "src/C.php",
        "<?php class C { public function run(Foo $f, int $n): Bar { return null; } }",
        &native,
    );
    assert_eq!(refs_from(&result, "run", EdgeKind::References), ["Bar", "Foo"]);
}

#[test]
fn recovery_u1_php_qualified_type_references_its_final_segment() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.methods = &["method_declaration"];
    let result = extract_checked(
        "src/C.php",
        "<?php class C { public function run(\\App\\Models\\User $u): void { } }",
        &native,
    );
    assert_eq!(refs_from(&result, "run", EdgeKind::References), ["User"]);
}

#[test]
fn recovery_u1_typescript_object_alias_members_are_methods_or_properties_by_shape() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    native.methods = &["method_signature"];
    native.properties = &["property_signature"];
    let result = extract_checked(
        "src/test.ts",
        "type Props = { onClick(): void; label: string; handler: () => void; };",
        &native,
    );
    assert_eq!(kinds_named(&result, "onClick"), [NodeKind::Method]);
    assert_eq!(kinds_named(&result, "label"), [NodeKind::Property]);
    assert_eq!(kinds_named(&result, "handler"), [NodeKind::Method]);
}

#[test]
fn recovery_u1_typescript_intersection_alias_contributes_its_object_members() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    native.properties = &["property_signature"];
    let result = extract_checked("src/test.ts", "type X = Base & { m: number };", &native);
    assert_eq!(kinds_named(&result, "m"), [NodeKind::Property]);
}

#[test]
fn recovery_u1_typescript_tuple_contract_literal_names_become_methods() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    let result = extract_checked(
        "src/test.ts",
        "type Routes = [Tab<\"home\">];",
        &native,
    );
    assert_eq!(kinds_named(&result, "home"), [NodeKind::Method]);
}

#[test]
fn recovery_u1_typescript_tuple_contract_non_identifier_string_is_not_a_method() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    let result = extract_checked("src/test.ts", "type Routes = [Tab<\"bad-name\">];", &native);
    assert!(kinds_named(&result, "bad-name").is_empty());
}

#[test]
fn recovery_u1_typescript_tuple_contract_collects_every_literal_argument() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    let result = extract_checked("src/test.ts", "type Routes = [Tab<\"home\", \"away\">];", &native);
    assert_eq!(kinds_named(&result, "home"), [NodeKind::Method]);
    assert_eq!(kinds_named(&result, "away"), [NodeKind::Method]);
}

#[test]
fn recovery_u1_typescript_tuple_contract_non_literal_argument_is_skipped() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    let result = extract_checked("src/test.ts", "type Routes = [Tab<Foo, \"home\">];", &native);
    assert!(kinds_named(&result, "Foo").is_empty());
    assert_eq!(kinds_named(&result, "home"), [NodeKind::Method]);
}

#[test]
fn recovery_u1_go_interface_methods_reference_their_parameter_and_result_types() {
    let mut native = Native::new("go", Language::Go);
    native.aliases = &["type_spec"];
    native.hooks = Box::new(GoTypeKinds);
    let result = extract_checked(
        "src/test.go",
        "package p\n\ntype I interface { M(a Foo) Bar }\n",
        &native,
    );
    assert_eq!(kinds_named(&result, "M"), [NodeKind::Method]);
    assert_eq!(refs_from(&result, "M", EdgeKind::References), ["Bar", "Foo"]);
}

#[test]
fn recovery_u1_go_embedded_struct_type_is_an_extends_of_the_aggregate() {
    let mut native = Native::new("go", Language::Go);
    native.aliases = &["type_spec"];
    native.hooks = Box::new(GoTypeKinds);
    let result = extract_checked("src/test.go", "package p\n\ntype S struct { Base }\n", &native);
    assert_eq!(kinds_named(&result, "S"), [NodeKind::Struct]);
    assert_eq!(refs_from(&result, "S", EdgeKind::Extends), ["Base"]);
}

#[test]
fn recovery_u1_go_alias_without_a_value_references_its_function_type() {
    let mut native = Native::new("go", Language::Go);
    native.aliases = &["type_spec"];
    let result = extract_checked(
        "src/test.go",
        "package p\n\ntype Handler func(Req) Resp\n",
        &native,
    );
    assert_eq!(refs_from(&result, "Handler", EdgeKind::References), ["Req", "Resp"]);
}

#[test]
fn recovery_u1_rust_public_alias_carries_public_visibility() {
    let mut native = Native::new("rust", Language::Rust);
    native.aliases = &["type_item"];
    native.metadata = Box::new(RustVisibility);
    let result = extract_checked("src/test.rs", "pub type Id = u32;", &native);
    assert_eq!(
        node_named(&result, "Id").map(|n| matches!(n.visibility, Some(Visibility::Public))),
        Some(true)
    );
}

#[test]
fn recovery_u1_rust_impl_associated_alias_is_qualified_by_its_owner() {
    let mut native = Native::new("rust", Language::Rust);
    native.aliases = &["type_item"];
    let result = extract_checked(
        "src/test.rs",
        "struct S;\nimpl Iterator for S { type Item = u8; }\n",
        &native,
    );
    assert_eq!(
        node_named(&result, "Item").map(|n| n.qualified_name.as_str()),
        Some("S::Item")
    );
}

#[test]
fn recovery_u1_c_typedef_of_an_enum_is_an_enum_node() {
    let mut native = Native::new("c", Language::C);
    native.aliases = &["type_definition"];
    native.enums = &["enum_specifier"];
    native.hooks = Box::new(CTypeKinds);
    let result = extract_checked("src/test.c", "typedef enum { A, B } Color;", &native);
    assert_eq!(kinds_named(&result, "Color"), [NodeKind::Enum]);
}

#[test]
fn recovery_u1_csharp_method_comment_between_parameters_is_skipped_and_both_types_are_kept() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.methods = &["method_declaration"];
    native.returns = "returns";
    let result = extract_checked(
        "src/C.cs",
        "class C { Foo Run(Bar b, /* sep */ Baz c) { return null; } }",
        &native,
    );
    assert_eq!(refs_from(&result, "Run", EdgeKind::References), ["Bar", "Baz", "Foo"]);
}

#[test]
fn recovery_u1_csharp_method_attribute_on_a_parameter_keeps_its_type() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.methods = &["method_declaration"];
    native.returns = "returns";
    let result = extract_checked(
        "src/C.cs",
        "class C { Foo Run([Key] Bar b, Baz c) { return null; } }",
        &native,
    );
    assert_eq!(refs_from(&result, "Run", EdgeKind::References), ["Bar", "Baz", "Foo"]);
}

#[test]
fn recovery_u1_csharp_primary_constructor_comment_before_a_parameter_is_skipped() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    let result = extract_checked("src/C.cs", "class C(/* di */ Foo f, Bar g) { }", &native);
    assert_eq!(refs_from(&result, "C", EdgeKind::References), ["Bar", "Foo"]);
}

#[test]
fn recovery_u1_csharp_primary_constructor_attribute_on_a_parameter_keeps_its_type() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    let result = extract_checked("src/C.cs", "class C([Key] Foo f, Bar g) { }", &native);
    assert_eq!(refs_from(&result, "C", EdgeKind::References), ["Bar", "Foo"]);
}

#[test]
fn recovery_u1_csharp_class_without_a_primary_constructor_references_no_parameter_types() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    let result = extract_checked("src/C.cs", "class C { }", &native);
    assert_eq!(refs_from(&result, "C", EdgeKind::References), Vec::<&str>::new());
}

/// Pinned `walkCsharpTypePosition` tuple_element branch (tree-sitter.ts:8482-8539): only the element's `type`
/// field is walked, so the element names `Code` and `Payload` are never references.
#[test]
fn recovery_u1_csharp_named_tuple_elements_reference_only_their_types() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    let result = extract_checked("src/C.cs", "class C { (Foo Code, Bar Payload) pair; }", &native);
    assert_eq!(refs_from(&result, "pair", EdgeKind::References), ["Bar", "Foo"]);
}

/// Pinned `BUILTIN_TYPE_NAMES` (tree-sitter-helpers.ts:68-84) skips a spelled `String` identifier and the last
/// segment of a qualified name; the ordinary `Foo` beside them still references.
#[test]
fn recovery_u1_csharp_builtin_spelled_identifiers_and_qualified_tails_are_not_references() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    let result = extract_checked(
        "src/C.cs",
        "class C { String s; System.String t; Foo f; }",
        &native,
    );
    assert!(refs_from(&result, "s", EdgeKind::References).is_empty());
    assert!(refs_from(&result, "t", EdgeKind::References).is_empty());
    assert_eq!(refs_from(&result, "f", EdgeKind::References), ["Foo"]);
}

/// Pinned `nullable_type` and `array_type` branches recurse into their named children, so the wrapped element type
/// is the reference.
#[test]
fn recovery_u1_csharp_nullable_and_array_wrappers_reference_their_element_type() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    let result = extract_checked("src/C.cs", "class C { Foo? a; Bar[] b; }", &native);
    assert_eq!(refs_from(&result, "a", EdgeKind::References), ["Foo"]);
    assert_eq!(refs_from(&result, "b", EdgeKind::References), ["Bar"]);
}

/// Pinned `PHP_PSEUDO_TYPES` (tree-sitter.ts:8289-8292) suppresses `self`, `parent` and `static` names in type
/// positions; the ordinary `Bar` parameter still references.
#[test]
fn recovery_u1_php_self_parent_and_static_return_and_parameter_types_are_not_references() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.methods = &["method_declaration"];
    let result = extract_checked(
        "src/C.php",
        "<?php class C { public function run(parent $p, Bar $b): self { return null; } public function make(): static { return null; } }",
        &native,
    );
    assert_eq!(refs_from(&result, "run", EdgeKind::References), ["Bar"]);
    assert_eq!(kinds_named(&result, "make"), [NodeKind::Method]);
    assert!(refs_from(&result, "make", EdgeKind::References).is_empty());
}

/// Pinned `extractPhpTypeRefs` (tree-sitter.ts:8549-8567) walks a `property_promotion_parameter`'s type child.
#[test]
fn recovery_u1_php_promoted_constructor_parameter_type_references_the_type() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.methods = &["method_declaration"];
    let result = extract_checked(
        "src/C.php",
        "<?php class C { public function __construct(public Foo $f) {} }",
        &native,
    );
    assert_eq!(refs_from(&result, "__construct", EdgeKind::References), ["Foo"]);
}

/// Pinned `extractPhpTypeRefs` walks a `variadic_parameter`'s type child (`Foo ...$xs`).
#[test]
fn recovery_u1_php_variadic_parameter_type_references_the_type() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.methods = &["method_declaration"];
    let result = extract_checked("src/C.php", "<?php class C { public function run(Foo ...$xs) {} }", &native);
    assert_eq!(refs_from(&result, "run", EdgeKind::References), ["Foo"]);
}

/// Pinned `walkPhpTypePosition` recurses through `intersection_type` (`A&B`), so each member references.
#[test]
fn recovery_u1_php_intersection_type_references_each_member() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.methods = &["method_declaration"];
    let result = extract_checked("src/C.php", "<?php class C { public function run(A&B $x) {} }", &native);
    assert_eq!(refs_from(&result, "run", EdgeKind::References), ["A", "B"]);
}

/// Test-only Go method signature: the parameters text, then the result text, as the pinned Go `signature_of` joins
/// them.
struct GoSignature;

impl MetadataHooks for GoSignature {
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let params = source.node_text(node.child_by_field_name("parameters")?);
        Some(match node.child_by_field_name("result").map(|r| source.node_text(r)) {
            Some(result) => format!("{params} {result}"),
            None => params.to_string(),
        })
    }
}

/// Pinned `extractGoInterfaceMethods` (tree-sitter.ts:4588-4613): the method's signature is the parameters, a space
/// and the result; each signature type reference sits at that type's own line and column.
#[test]
fn recovery_u1_go_interface_method_signature_is_parameters_then_result_and_references_locate_their_types() {
    let mut native = Native::new("go", Language::Go);
    native.aliases = &["type_spec"];
    native.hooks = Box::new(GoTypeKinds);
    native.metadata = Box::new(GoSignature);
    let source = "package p\n\ntype I interface { M(a Foo) Bar }\n";
    let result = extract_checked("src/test.go", source, &native);
    assert_eq!(
        node_named(&result, "M").and_then(|n| n.signature.clone()),
        Some("(a Foo) Bar".to_string())
    );
    let line_start = source.find("type I").unwrap_or(0);
    let at = |needle: &str| (source.find(needle).unwrap_or(0) - line_start) as u32;
    let owner = node_named(&result, "M").map(|n| n.id.clone()).unwrap_or_default();
    let mut refs: Vec<(&str, u32, u32)> = result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == owner && r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect();
    refs.sort();
    assert_eq!(refs, [("Bar", 3, at("Bar")), ("Foo", 3, at("Foo"))]);
}

/// Pinned `extractTsTypeAliasMembers` (tree-sitter.ts:4623-4645): only property and method signatures become
/// members, so an index signature and a call signature are skipped.
#[test]
fn recovery_u1_typescript_alias_skips_index_and_call_signatures_and_keeps_the_property() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    native.methods = &["method_signature"];
    native.properties = &["property_signature"];
    let result = extract_checked("src/test.ts", "type P = { [k: string]: X; (): void; ok: number; };", &native);
    assert_eq!(kinds_named(&result, "ok"), [NodeKind::Property]);
    assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Method));
}

/// Pinned: a member is qualified by its alias, `<alias>::<member>`, and its signature is the member's own text.
#[test]
fn recovery_u1_typescript_alias_member_is_qualified_by_the_alias_with_its_own_text_as_signature() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    native.properties = &["property_signature"];
    let result = extract_checked("src/test.ts", "type P = { ok: number; };", &native);
    assert_eq!(
        node_named(&result, "ok").map(|n| (n.qualified_name.as_str(), n.signature.as_deref())),
        Some(("P::ok", Some("ok: number")))
    );
}

/// Pinned `isTsFunctionTypedProperty` (tree-sitter.ts:4664-4672) looks only at an immediate function type, so a
/// nested one stays a property, and an unannotated property is a property too.
#[test]
fn recovery_u1_typescript_alias_property_with_a_nested_function_type_stays_a_property() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    native.methods = &["method_signature"];
    native.properties = &["property_signature"];
    let result = extract_checked("src/test.ts", "type P = { h: Array<() => void>; flag; };", &native);
    assert_eq!(kinds_named(&result, "h"), [NodeKind::Property]);
    assert_eq!(kinds_named(&result, "flag"), [NodeKind::Property]);
}

/// Pinned `extractTsTupleContractNames` (tree-sitter.ts:4696-4739): a non-string literal names nothing, and the
/// string literal beside it does.
#[test]
fn recovery_u1_typescript_tuple_contract_non_string_literal_names_nothing_and_the_string_beside_it_does() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    let result = extract_checked("src/test.ts", "type Routes = [Tab<1, \"home\">];", &native);
    assert!(kinds_named(&result, "1").is_empty());
    assert_eq!(kinds_named(&result, "home"), [NodeKind::Method]);
}

/// Pinned: only a direct generic argument is a candidate name, so a nested generic yields nothing and its sibling
/// literal still names a method.
#[test]
fn recovery_u1_typescript_tuple_contract_nested_generic_argument_names_nothing() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    let result = extract_checked("src/test.ts", "type Routes = [Tab<Foo<\"x\">, \"home\">];", &native);
    assert!(kinds_named(&result, "x").is_empty());
    assert_eq!(kinds_named(&result, "home"), [NodeKind::Method]);
}

/// Pinned: every tuple entry contributes its own names.
#[test]
fn recovery_u1_typescript_tuple_contract_collects_names_from_every_tuple_entry() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    let result = extract_checked("src/test.ts", "type Routes = [Tab<\"a\">, Tab<\"b\">];", &native);
    assert_eq!(kinds_named(&result, "a"), [NodeKind::Method]);
    assert_eq!(kinds_named(&result, "b"), [NodeKind::Method]);
}

/// Pinned: the tuple method is qualified by its alias, and its signature is the entry text with whitespace collapsed.
#[test]
fn recovery_u1_typescript_tuple_contract_member_is_qualified_and_its_signature_is_whitespace_collapsed() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    let result = extract_checked("src/test.ts", "type Routes = [Tab<\n  \"home\" >];", &native);
    assert_eq!(
        node_named(&result, "home").map(|n| (n.qualified_name.as_str(), n.signature.as_deref())),
        Some(("Routes::home", Some("Tab< \"home\" >")))
    );
}

/// Pinned `extractTsTupleContractNames` (tree-sitter.ts:4710): an alias with no tuple names nothing, even when its
/// generic argument is a string literal.
#[test]
fn recovery_u1_typescript_tuple_contract_without_a_tuple_names_nothing() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    let result = extract_checked("src/test.ts", "type Routes = Tab<\"home\">;", &native);
    assert!(kinds_named(&result, "home").is_empty());
}

/// Pinned `extractTsTupleContractNames` (tree-sitter.ts:4714-4716): a plain tuple entry names nothing, while a generic
/// entry beside it still names its literal.
#[test]
fn recovery_u1_typescript_tuple_contract_mixed_plain_and_generic_elements_name_only_the_generic() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    let result = extract_checked("src/test.ts", "type Routes = [Foo, Tab<\"home\">];", &native);
    assert!(kinds_named(&result, "Foo").is_empty());
    assert_eq!(kinds_named(&result, "home"), [NodeKind::Method]);
}

/// Pinned `extractGoInterfaceMethods` (tree-sitter.ts:4598-4600): with no signature hook the method has no signature.
#[test]
fn recovery_u1_go_interface_method_without_a_signature_hook_has_no_signature() {
    let mut native = Native::new("go", Language::Go);
    native.aliases = &["type_spec"];
    native.hooks = Box::new(GoTypeKinds);
    let result = extract_checked("src/test.go", "package p\n\ntype I interface { M(a Foo) Bar }\n", &native);
    assert_eq!(kinds_named(&result, "M"), [NodeKind::Method]);
    assert_eq!(node_named(&result, "M").and_then(|n| n.signature.clone()), None);
}

/// Pinned `extractGoInterfaceMethods` (tree-sitter.ts:4592-4600): each method is created under its interface, so the
/// interface contains it.
#[test]
fn recovery_u1_go_interface_method_is_contained_by_its_interface() {
    let mut native = Native::new("go", Language::Go);
    native.aliases = &["type_spec"];
    native.hooks = Box::new(GoTypeKinds);
    let result = extract_checked("src/test.go", "package p\n\ntype I interface { M(a Foo) Bar }\n", &native);
    let iface = node_named(&result, "I").map(|n| n.id.clone()).unwrap_or_default();
    let method = node_named(&result, "M").map(|n| n.id.clone()).unwrap_or_default();
    assert!(result
        .edges
        .iter()
        .any(|e| e.kind == EdgeKind::Contains && e.source == iface && e.target == method));
}

/// Pinned `walkPhpTypePosition` (tree-sitter.ts:8579-8589): a qualified type whose final segment is a pseudo-type
/// names nothing; the ordinary qualified type beside it still references.
#[test]
fn recovery_u1_php_qualified_pseudo_final_segment_references_nothing() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.methods = &["method_declaration"];
    let result = extract_checked(
        "src/C.php",
        "<?php class C { public function run(\\App\\parent $p, \\App\\Models\\User $u) {} }",
        &native,
    );
    assert_eq!(refs_from(&result, "run", EdgeKind::References), ["User"]);
}
