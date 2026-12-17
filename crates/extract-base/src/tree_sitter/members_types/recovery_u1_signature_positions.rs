// codechi:test zit
//! Recovery U1, signature positions: Dart and Scala signature walks, the empty configured field fallbacks, the C# and
//! PHP composite type positions, and the TypeScript alias member and tuple bounds, asserted through the entry point with
//! each language's own grammar.

use super::native_fixture::Native;
use super::observe::{all_refs, extract_checked, kinds_named, nodes_named, refs_from};
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// Pinned Dart branch of `extractTypeAnnotations` (tree-sitter.ts:8334-8359) unwraps a `method_signature` to its inner
/// signature. Only a member with a body parses as `method_signature`; a bodiless one is `declaration >
/// function_signature`, so the fixtures here carry bodies.
#[test]
fn recovery_u1_dart_method_signature_references_parameter_and_return_types() {
    let mut native = Native::new("dart", Language::Dart);
    native.classes = &["class_definition"];
    native.methods = &["method_signature"];
    let result = extract_checked("src/a.dart", "class A { Foo run(Bar b) { return x; } }", &native);
    assert_eq!(all_refs(&result, EdgeKind::References), ["Bar", "Foo"]);
}

#[test]
fn recovery_u1_dart_getter_signature_is_unwrapped_to_its_return_type() {
    let mut native = Native::new("dart", Language::Dart);
    native.classes = &["class_definition"];
    native.methods = &["method_signature"];
    let result = extract_checked("src/a.dart", "class A { Foo get value => x; }", &native);
    assert_eq!(all_refs(&result, EdgeKind::References), ["Foo"]);
}

#[test]
fn recovery_u1_dart_redirecting_factory_references_only_the_upper_camel_target() {
    let mut native = Native::new("dart", Language::Dart);
    native.classes = &["class_definition"];
    native.methods = &["redirecting_factory_constructor_signature"];
    let result = extract_checked(
        "src/a.dart",
        "class A { factory A.make() = _$QuestionImpl.fromJson; }",
        &native,
    );
    let references = all_refs(&result, EdgeKind::References);
    assert!(references.contains(&"_$QuestionImpl"));
    assert!(!references.contains(&"fromJson"));
}

#[test]
fn recovery_u1_dart_typedef_references_its_aliased_function_parameter_types() {
    let mut native = Native::new("dart", Language::Dart);
    native.aliases = &["type_alias"];
    let result = extract_checked(
        "src/a.dart",
        "typedef ReportCallback = void Function(Report r);",
        &native,
    );
    assert_eq!(refs_from(&result, "ReportCallback", EdgeKind::References), ["Report"]);
}

#[test]
fn recovery_u1_scala_every_parameter_list_contributes_type_references() {
    let mut native = Native::new("scala", Language::Scala);
    native.functions = &["function_definition"];
    let result = extract_checked(
        "src/a.scala",
        "def f(a: Foo)(implicit m: Bar): Baz = a",
        &native,
    );
    assert_eq!(refs_from(&result, "f", EdgeKind::References), ["Bar", "Baz", "Foo"]);
}

#[test]
fn recovery_u1_scala_type_parameter_bounds_reference_the_bound() {
    let mut native = Native::new("scala", Language::Scala);
    native.functions = &["function_definition"];
    let result = extract_checked("src/a.scala", "def g[A: Monoid](x: A): A = x", &native);
    assert!(refs_from(&result, "g", EdgeKind::References).contains(&"Monoid"));
}

#[test]
fn recovery_u1_typescript_empty_configured_fields_fall_back_to_the_default_fields() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.functions = &["function_declaration"];
    native.params = "";
    native.returns = "";
    let result = extract_checked("src/test.ts", "function run(b: Bar): Foo { return null; }", &native);
    assert_eq!(refs_from(&result, "run", EdgeKind::References), ["Bar", "Foo", "Foo"]);
}

#[test]
fn recovery_u1_csharp_generic_field_type_references_the_head_and_its_argument() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    let result = extract_checked("src/C.cs", "class C { List<Foo> items; }", &native);
    assert_eq!(refs_from(&result, "items", EdgeKind::References), ["Foo", "List"]);
}

#[test]
fn recovery_u1_csharp_property_initializer_calls_are_owned_by_the_property() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.properties = &["property_declaration"];
    native.calls = &["invocation_expression"];
    let result = extract_checked("src/C.cs", "class C { public int V { get; } = Make(); }", &native);
    assert_eq!(refs_from(&result, "V", EdgeKind::Calls), ["Make"]);
}

#[test]
fn recovery_u1_php_optional_parameter_type_references_the_named_type() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.methods = &["method_declaration"];
    let result = extract_checked(
        "src/C.php",
        "<?php class C { public function run(?Foo $f) { } }",
        &native,
    );
    assert_eq!(refs_from(&result, "run", EdgeKind::References), ["Foo"]);
}

#[test]
fn recovery_u1_php_typed_property_field_config_emits_no_type_reference() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.fields = &["property_declaration"];
    let result = extract_checked("src/C.php", "<?php class C { public Foo $p; }", &native);
    assert_eq!(kinds_named(&result, "p"), [NodeKind::Field]);
    assert!(refs_from(&result, "p", EdgeKind::References).is_empty());
}

/// Test-only `extractPropertyName` hook: a PHP property declaration is named by its element's `variable_name > name`.
/// Without it the pinned property name chain (tree-sitter.ts:3089-3098: hook, `name`, `property`, `identifier`) finds
/// nothing on a `property_declaration` and creates no property.
struct PhpElementName;

impl LanguageHooks for PhpElementName {
    fn property_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let mut cursor = node.walk();
        let element = node.named_children(&mut cursor).find(|c| c.kind() == "property_element")?;
        let variable = element.child_by_field_name("name")?;
        let mut inner = variable.walk();
        let name = variable.named_children(&mut inner).find(|c| c.kind() == "name")?;
        Some(source.node_text(name).to_string())
    }
}

/// Pinned `extractProperty` (tree-sitter.ts:3138-3143) walks the created property's type positions; the PHP path
/// (tree-sitter.ts:8549-8567) takes the declaration's direct `named_type`.
#[test]
fn recovery_u1_php_typed_property_references_its_type_through_the_property_config() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.properties = &["property_declaration"];
    native.hooks = Box::new(PhpElementName);
    let result = extract_checked("src/C.php", "<?php class C { public Foo $p; }", &native);
    assert_eq!(refs_from(&result, "p", EdgeKind::References), ["Foo"]);
}

#[test]
fn recovery_u1_php_typed_property_signature_prefixes_the_type_to_the_dollar_name() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.fields = &["property_declaration"];
    let result = extract_checked("src/C.php", "<?php class C { public int $x = 1; }", &native);
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Field, Some("int $x"))]);
}

#[test]
fn recovery_u1_typescript_non_function_property_signature_is_a_property() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    native.properties = &["property_signature"];
    let result = extract_checked("src/test.ts", "type P = { flag: boolean };", &native);
    assert_eq!(kinds_named(&result, "flag"), [NodeKind::Property]);
}

#[test]
fn recovery_u1_typescript_generic_arguments_of_an_alias_contribute_no_members() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    native.properties = &["property_signature"];
    let result = extract_checked("src/test.ts", "type Q = Promise<{ ok: true }>;", &native);
    assert!(kinds_named(&result, "ok").is_empty());
}

#[test]
fn recovery_u1_typescript_alias_member_type_references_belong_to_the_alias() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    native.properties = &["property_signature"];
    let result = extract_checked("src/test.ts", "type Props = { m: Foo };", &native);
    assert_eq!(kinds_named(&result, "m"), [NodeKind::Property]);
    assert!(refs_from(&result, "Props", EdgeKind::References).contains(&"Foo"));
    assert!(refs_from(&result, "m", EdgeKind::References).is_empty());
}

#[test]
fn recovery_u1_typescript_tuple_nested_seven_deep_is_collected() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    let source = format!("type R = {}Tab<\"deep\">{};", "[".repeat(7), "]".repeat(7));
    let result = extract_checked("src/test.ts", &source, &native);
    assert_eq!(kinds_named(&result, "deep"), [NodeKind::Method]);
}

#[test]
fn recovery_u1_typescript_tuple_nested_eight_deep_is_not_collected() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    let source = format!("type R = {}Tab<\"deep\">{};", "[".repeat(8), "]".repeat(8));
    let result = extract_checked("src/test.ts", &source, &native);
    assert!(kinds_named(&result, "deep").is_empty());
}

#[test]
fn recovery_u1_typescript_tuple_contract_signature_is_capped_at_one_hundred_twenty_characters() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    let entry = format!("Tab<\"long\"{}>", ", Foo".repeat(40));
    let result = extract_checked("src/test.ts", &format!("type R = [{entry}];"), &native);
    assert_eq!(nodes_named(&result, "long"), vec![(NodeKind::Method, Some(&entry[..120]))]);
}

#[test]
fn recovery_u1_dart_setter_signature_references_its_parameter_type() {
    let mut native = Native::new("dart", Language::Dart);
    native.classes = &["class_definition"];
    native.methods = &["method_signature"];
    let result = extract_checked("src/a.dart", "class A { set value(Bar b) {} }", &native);
    assert!(all_refs(&result, EdgeKind::References).contains(&"Bar"));
}

#[test]
fn recovery_u1_dart_constructor_signature_references_its_parameter_type() {
    let mut native = Native::new("dart", Language::Dart);
    native.classes = &["class_definition"];
    native.methods = &["method_signature", "constructor_signature"];
    let result = extract_checked("src/a.dart", "class A { A.named(Bar b); }", &native);
    assert!(all_refs(&result, EdgeKind::References).contains(&"Bar"));
}

#[test]
fn recovery_u1_dart_factory_signature_references_its_parameter_type() {
    let mut native = Native::new("dart", Language::Dart);
    native.classes = &["class_definition"];
    native.methods = &["method_signature", "factory_constructor_signature"];
    let result = extract_checked("src/a.dart", "class A { factory A.make(Bar b) => throw 1; }", &native);
    assert!(all_refs(&result, EdgeKind::References).contains(&"Bar"));
}

#[test]
fn recovery_u1_csharp_property_type_references_its_type() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.properties = &["property_declaration"];
    let result = extract_checked("src/C.cs", "class C { public Foo P { get; } }", &native);
    assert_eq!(refs_from(&result, "P", EdgeKind::References), ["Foo"]);
}

#[test]
fn recovery_u1_php_union_parameter_type_references_each_member() {
    let mut native = Native::new("php", Language::Php);
    native.classes = &["class_declaration"];
    native.methods = &["method_declaration"];
    let result = extract_checked(
        "src/C.php",
        "<?php class C { public function run(Foo|Bar $f) { } }",
        &native,
    );
    assert_eq!(refs_from(&result, "run", EdgeKind::References), ["Bar", "Foo"]);
}

#[test]
fn recovery_u1_typescript_tuple_entries_without_a_literal_name_become_no_methods() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    let result = extract_checked("src/test.ts", "type R = [Foo, Tab<Bar>];", &native);
    assert!(kinds_named(&result, "Foo").is_empty());
    assert!(kinds_named(&result, "Bar").is_empty());
}

/// Pinned `extractTypeAnnotations` (tree-sitter.ts:8370-8401): a configured parameters field that is absent walks no
/// parameter type; the default field, present, walks it. Either way the return type is walked twice, once as the
/// `return_type` field and once as the direct `type_annotation` child, as the empty-fields case above records.
#[test]
fn guard_u1_typescript_absent_configured_parameters_field_walks_no_parameter_type() {
    let source = "function run(b: Bar): Foo { return null; }";
    let mut absent = Native::new("typescript", Language::Typescript);
    absent.functions = &["function_declaration"];
    absent.params = "absent_parameters_field";
    let mut present = Native::new("typescript", Language::Typescript);
    present.functions = &["function_declaration"];
    assert_eq!(
        refs_from(&extract_checked("src/test.ts", source, &absent), "run", EdgeKind::References),
        ["Foo", "Foo"]
    );
    assert_eq!(
        refs_from(&extract_checked("src/test.ts", source, &present), "run", EdgeKind::References),
        ["Bar", "Foo", "Foo"]
    );
}
