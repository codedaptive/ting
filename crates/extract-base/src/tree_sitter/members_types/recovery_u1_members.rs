// codechi:test rit
//! Recovery U1, members: property, field and constant contracts from the pinned extractor, asserted through the entry
//! point with each language's own grammar. A failure here is a behaviour gap against the pin.

use super::native_fixture::Native;
use super::observe::{all_refs, extract_checked, kinds_named, node_named, nodes_named, refs_from};
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::MetadataHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// Java's `final` modifier marks a field constant, as the pin's `isConst` hook does for Java and C#.
struct FinalIsConst;

impl MetadataHooks for FinalIsConst {
    fn is_const(&self, node: Node) -> bool {
        (0..node.child_count()).filter_map(|i| node.child(i)).any(|m| {
            m.kind() == "modifiers" && (0..m.child_count()).filter_map(|j| m.child(j)).any(|k| k.kind() == "final")
        })
    }
}

#[test]
fn recovery_u1_js_field_definition_name_comes_from_the_property_field() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.classes = &["class_declaration"];
    native.properties = &["field_definition"];
    let result = extract_checked("src/test.js", "class A { count = 1; }", &native);
    assert_eq!(nodes_named(&result, "count"), vec![(NodeKind::Property, Some("count"))]);
}

#[test]
fn recovery_u1_csharp_property_signature_is_declared_type_then_name() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.properties = &["property_declaration"];
    let result = extract_checked("src/C.cs", "class C { public int Value { get; set; } }", &native);
    assert_eq!(nodes_named(&result, "Value"), vec![(NodeKind::Property, Some("int Value"))]);
}

#[test]
fn recovery_u1_csharp_property_accessor_body_calls_are_owned_by_the_property() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.properties = &["property_declaration"];
    native.calls = &["invocation_expression"];
    let result = extract_checked(
        "src/C.cs",
        "class C { public int V { get { return Compute(); } } }",
        &native,
    );
    assert_eq!(refs_from(&result, "V", EdgeKind::Calls), ["Compute"]);
}

#[test]
fn recovery_u1_csharp_target_typed_new_instantiates_the_declared_member_type() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    let result = extract_checked("src/C.cs", "class C { Widget w = new(); }", &native);
    assert_eq!(refs_from(&result, "w", EdgeKind::Instantiates), ["Widget"]);
}

#[test]
fn recovery_u1_csharp_explicit_type_initializer_instantiates_nothing_for_the_member() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    let result = extract_checked("src/C.cs", "class C { Widget w = Make(); }", &native);
    assert_eq!(refs_from(&result, "w", EdgeKind::Instantiates), Vec::<&str>::new());
}

#[test]
fn recovery_u1_java_final_field_is_a_constant_without_an_export_flag() {
    let mut native = Native::new("java", Language::Java);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    native.metadata = Box::new(FinalIsConst);
    let result = extract_checked(
        "src/C.java",
        "class C { static final int LIMIT = 3; int plain; }",
        &native,
    );
    assert_eq!(kinds_named(&result, "LIMIT"), [NodeKind::Constant]);
    assert_eq!(node_named(&result, "LIMIT").map(|n| n.is_exported), Some(None));
    assert_eq!(kinds_named(&result, "plain"), [NodeKind::Field]);
}

#[test]
fn recovery_u1_csharp_wrapped_declarators_each_become_a_typed_field() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    let result = extract_checked("src/C.cs", "class C { int a, b; }", &native);
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Field, Some("int a"))]);
    assert_eq!(nodes_named(&result, "b"), vec![(NodeKind::Field, Some("int b"))]);
}

#[test]
fn recovery_u1_csharp_field_initializer_calls_are_owned_by_the_field() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    native.calls = &["invocation_expression"];
    let result = extract_checked("src/C.cs", "class C { int a = Make(); }", &native);
    assert_eq!(refs_from(&result, "a", EdgeKind::Calls), ["Make"]);
}

#[test]
fn recovery_u1_php_property_element_is_a_field_named_by_its_dollar_signature() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.fields = &["property_declaration"];
    native.calls = &["function_call_expression"];
    let result = extract_checked("src/C.php", "<?php class C { public $x = make(); }", &native);
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Field, Some("$x"))]);
    assert_eq!(refs_from(&result, "x", EdgeKind::Calls), Vec::<&str>::new());
}

/// The pinned `property_name` hook: an empty answer names nothing and does not fall back to the name field.
struct EmptyPropertyName;

impl LanguageHooks for EmptyPropertyName {
    fn property_name(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        Some(String::new())
    }
}

/// The pinned `property_name` hook: a non-empty answer names the member.
struct AliasPropertyName;

impl LanguageHooks for AliasPropertyName {
    fn property_name(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        Some("alias".to_string())
    }
}

/// The pinned `isStatic` hook: a member's own `static` keyword.
struct StaticKeyword;

impl MetadataHooks for StaticKeyword {
    fn is_static(&self, node: Node) -> Option<bool> {
        Some((0..node.child_count()).filter_map(|i| node.child(i)).any(|c| c.kind() == "static"))
    }
}

fn ts_fields() -> Native {
    let mut native = Native::new("typescript", Language::Typescript);
    native.classes = &["class_declaration"];
    native.fields = &["public_field_definition"];
    native
}

fn ts_properties() -> Native {
    let mut native = Native::new("typescript", Language::Typescript);
    native.classes = &["class_declaration"];
    native.properties = &["public_field_definition"];
    native
}

#[test]
fn recovery_u1_typescript_direct_name_field_fallback_adds_no_signature() {
    let result = extract_checked("src/test.ts", "class A { count: number = 1; }", &ts_fields());
    assert_eq!(nodes_named(&result, "count"), vec![(NodeKind::Field, None)]);
}

#[test]
fn recovery_u1_typescript_field_without_a_type_adds_no_signature() {
    let result = extract_checked("src/test.ts", "class A { count = make(); }", &ts_fields());
    assert_eq!(nodes_named(&result, "count"), vec![(NodeKind::Field, None)]);
}

#[test]
fn recovery_u1_typescript_property_signature_is_its_type_then_name() {
    let result = extract_checked("src/test.ts", "class A { count: number = 1; }", &ts_properties());
    assert_eq!(nodes_named(&result, "count"), vec![(NodeKind::Property, Some("number count"))]);
}

#[test]
fn guard_u1_typescript_property_without_a_type_is_signed_by_its_name() {
    let result = extract_checked("src/test.ts", "class A { count = make(); }", &ts_properties());
    assert_eq!(nodes_named(&result, "count"), vec![(NodeKind::Property, Some("count"))]);
}

#[test]
fn recovery_u1_typescript_property_without_a_hook_is_named_by_its_name_field() {
    let result = extract_checked("src/test.ts", "class A { count: number = 1; }", &ts_properties());
    assert_eq!(kinds_named(&result, "count"), [NodeKind::Property]);
}

#[test]
fn guard_u1_typescript_empty_property_name_hook_names_no_property() {
    let mut native = ts_properties();
    native.hooks = Box::new(EmptyPropertyName);
    let result = extract_checked("src/test.ts", "class A { count: number = 1; }", &native);
    assert!(kinds_named(&result, "count").is_empty());
}

#[test]
fn guard_u1_typescript_property_name_hook_names_the_property_over_its_name_field() {
    let mut native = ts_properties();
    native.hooks = Box::new(AliasPropertyName);
    let result = extract_checked("src/test.ts", "class A { count: number = 1; }", &native);
    assert_eq!(kinds_named(&result, "alias"), [NodeKind::Property]);
    assert!(kinds_named(&result, "count").is_empty());
}

#[test]
fn recovery_u1_typescript_static_field_is_static_and_a_plain_field_is_not() {
    let mut native = ts_fields();
    native.metadata = Box::new(StaticKeyword);
    let result = extract_checked(
        "src/test.ts",
        "class A { static count: number = 1; plain: number = 2; }",
        &native,
    );
    assert_eq!(node_named(&result, "count").and_then(|n| n.is_static), Some(true));
    assert_eq!(node_named(&result, "plain").and_then(|n| n.is_static), Some(false));
}

#[test]
fn recovery_u1_csharp_target_typed_new_on_a_predefined_type_instantiates_nothing() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    let result = extract_checked("src/C.cs", "class C { int n = new(); }", &native);
    assert_eq!(refs_from(&result, "n", EdgeKind::Instantiates), Vec::<&str>::new());
}

#[test]
fn recovery_u1_typescript_property_signature_signature_is_its_type_then_name() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.interfaces = &["interface_declaration"];
    native.properties = &["property_signature"];
    let result = extract_checked(
        "src/test.ts",
        "interface Stats { counts: Record<string, number>; }",
        &native,
    );
    assert_eq!(
        nodes_named(&result, "counts"),
        vec![(NodeKind::Property, Some("Record<string, number> counts"))]
    );
}

#[test]
fn recovery_u1_typescript_property_decorator_and_type_are_references_of_the_property() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.classes = &["class_declaration"];
    native.properties = &["public_field_definition"];
    let result = extract_checked("src/test.ts", "class A { @Inject() svc: Foo; }", &native);
    assert_eq!(refs_from(&result, "svc", EdgeKind::Decorates), ["Inject"]);
    assert_eq!(refs_from(&result, "svc", EdgeKind::References), ["Foo"]);
}

/// Pinned `propertyBodies` (4fdda779 tree-sitter.ts:3243-3249) pushes each accessor body and then the initializer `value`,
/// so the calls are recorded in that order.
#[test]
fn recovery_u1_csharp_property_accessor_bodies_precede_the_initializer_in_call_order() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.properties = &["property_declaration"];
    native.calls = &["invocation_expression"];
    let result = extract_checked(
        "src/C.cs",
        "class C { public int V { get { return A(); } } = Make(); }",
        &native,
    );
    let owner = node_named(&result, "V").map(|n| n.id.clone()).unwrap_or_default();
    let calls: Vec<&str> = result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == owner && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .map(|r| r.reference_name.as_str())
        .collect();
    assert_eq!(calls, ["A", "Make"]);
}

/// Pinned `extractTargetTypedNew` (tree-sitter.ts:3180-3195) emits from the member, at the `new` expression.
#[test]
fn recovery_u1_csharp_target_typed_new_is_referenced_at_its_expression_from_the_field() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    let source = "class C { Widget w = new(); }";
    let result = extract_checked("src/C.cs", source, &native);
    let owner = node_named(&result, "w").map(|n| n.id.clone()).unwrap_or_default();
    let at = source.find("new()").map_or(0, |i| i as u32);
    let refs: Vec<(&str, u32, u32)> = result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == owner && r.reference_kind == ReferenceKind::Edge(EdgeKind::Instantiates))
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect();
    assert_eq!(refs, [("Widget", 1, at)]);
}

/// Pinned `extractField` PHP branch (tree-sitter.ts:3230-3256): the modifiers are not the type, and the type
/// text is prefixed to the `$name` signature.
#[test]
fn recovery_u1_php_static_nullable_property_signature_is_its_type_then_dollar_name() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.fields = &["property_declaration"];
    let result = extract_checked("src/C.php", "<?php class C { public static ?Foo $x; }", &native);
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Field, Some("?Foo $x"))]);
}

/// Pinned PHP branch: every property element takes the declaration's type and its own `$name`.
#[test]
fn recovery_u1_php_property_elements_each_take_the_declared_type_and_their_own_name() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.fields = &["property_declaration"];
    let result = extract_checked("src/C.php", "<?php class C { public int $a = 1, $b = 2; }", &native);
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Field, Some("int $a"))]);
    assert_eq!(nodes_named(&result, "b"), vec![(NodeKind::Field, Some("int $b"))]);
}

/// Pinned `extractProperty` name chain (tree-sitter.ts:3092-3096) reads the literal `name` field, never the
/// extractor's configured name field, so a configured `type` name field does not rename the C# property `int`.
#[test]
fn recovery_u1_csharp_property_is_named_by_the_literal_name_field_not_the_configured_one() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.properties = &["property_declaration"];
    native.name = "type";
    let result = extract_checked("src/C.cs", "class C { public int Value { get; set; } }", &native);
    assert_eq!(nodes_named(&result, "Value"), vec![(NodeKind::Property, Some("int Value"))]);
    assert!(kinds_named(&result, "int").is_empty());
}

/// Pinned `extractProperty` (tree-sitter.ts:3092-3098): a C# indexer has no `name` field, no `property` field and
/// no direct `identifier` child, so with no hook answer its name is null and no property is created.
#[test]
fn recovery_u1_csharp_indexer_as_a_property_has_no_name_and_mints_no_property() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.properties = &["indexer_declaration"];
    let result = extract_checked(
        "src/C.cs",
        "class C { public int this[int i] { get { return 0; } } }",
        &native,
    );
    assert_eq!(kinds_named(&result, "C"), [NodeKind::Class]);
    assert!(result.nodes.iter().all(|n| n.kind != NodeKind::Property));
}

/// Pinned generic type search (tree-sitter.ts:3117-3127): modifiers are not the type, so the declared type prefixes
/// the name and the initializer after the accessors does not change it.
#[test]
fn recovery_u1_csharp_property_signature_skips_modifiers_and_takes_the_type_before_its_initializer() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.properties = &["property_declaration"];
    let result = extract_checked("src/C.cs", "class C { public static int V { get; } = Make(); }", &native);
    assert_eq!(nodes_named(&result, "V"), vec![(NodeKind::Property, Some("int V"))]);
}

/// Pinned `propertyBodies` returns no bodies outside C# and VB.NET (4fdda779 tree-sitter.ts:3241), and the property branch of
/// `visitNode` (tree-sitter.ts:1778-1796) walks only those bodies, then skips the children. A TypeScript property
/// configured as a property therefore records no call from its initializer, from the property or anyone else.
#[test]
fn recovery_u1_typescript_property_initializer_is_not_walked_outside_csharp() {
    let result = extract_checked("src/test.ts", "class A { count = Make(); }", &ts_properties());
    assert_eq!(kinds_named(&result, "count"), [NodeKind::Property]);
    assert!(all_refs(&result, EdgeKind::Calls).is_empty());
}

/// Pinned `extractField` (tree-sitter.ts:3204): with no static hook every field is non-static (`?? false`).
#[test]
fn recovery_u1_typescript_field_is_not_static_without_a_static_hook() {
    let result = extract_checked(
        "src/test.ts",
        "class A { static count: number = 1; plain: number = 2; }",
        &ts_fields(),
    );
    assert_eq!(node_named(&result, "count").and_then(|n| n.is_static), Some(false));
    assert_eq!(node_named(&result, "plain").and_then(|n| n.is_static), Some(false));
}

/// Pinned `extractField` type search (tree-sitter.ts:3265-3267): modifiers and annotations are not the field type.
#[test]
fn recovery_u1_java_field_signature_skips_modifiers_and_annotations_to_its_type() {
    let mut native = Native::new("java", Language::Java);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    let result = extract_checked("src/C.java", "class C { @Ann private static int a; }", &native);
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Field, Some("int a"))]);
}

/// Pinned `extractField` declarator name (tree-sitter.ts:3272-3273) reads the declarator's literal `name` field,
/// never the extractor's configured name field, so a configured `value` name field does not name the field `1`.
#[test]
fn recovery_u1_java_declarator_is_named_by_its_literal_name_field_not_the_configured_one() {
    let mut native = Native::new("java", Language::Java);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    native.name = "value";
    let result = extract_checked("src/C.java", "class C { int a = 1; }", &native);
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Field, Some("int a"))]);
    assert!(kinds_named(&result, "1").is_empty());
}

/// Pinned `extractField` (tree-sitter.ts:3318-3320): each C# initializer's calls are owned by its own field, and the
/// stack is restored, so the following field's initializer is owned by that field.
#[test]
fn recovery_u1_csharp_field_initializer_stack_is_restored_for_the_following_field() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    native.calls = &["invocation_expression"];
    let result = extract_checked("src/C.cs", "class C { int a = Make(); int b = Other(); }", &native);
    assert_eq!(refs_from(&result, "a", EdgeKind::Calls), ["Make"]);
    assert_eq!(refs_from(&result, "b", EdgeKind::Calls), ["Other"]);
}

/// Pinned `extractField` direct-name fallback (tree-sitter.ts:3324-3328): only a `name` field or a direct
/// `identifier` child names the fallback field. A JavaScript `field_definition` names its key in the `property` field
/// with a `property_identifier`, so configured as a field it has no fallback name and creates no field.
#[test]
fn recovery_u1_js_field_definition_as_a_field_has_no_fallback_name_and_mints_no_field() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.classes = &["class_declaration"];
    native.fields = &["field_definition"];
    let result = extract_checked("src/test.js", "class A { count = 1; }", &native);
    assert_eq!(kinds_named(&result, "A"), [NodeKind::Class]);
    assert!(result.nodes.iter().all(|n| n.kind != NodeKind::Field));
}
