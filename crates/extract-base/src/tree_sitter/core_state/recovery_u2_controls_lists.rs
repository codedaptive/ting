// codechi:test zit
//! Recovery U2, controls: the kind-list and scalar mappings of LanguageExtractor. A configured mapping mints its kind
//! through the walker; the trait default (an empty slice, or the conventional field name) mints nothing or reads the
//! conventional field. Each case binds its own native grammar, so no kernel-existence credit is taken.

use super::native_fixture::Native;
use super::observe::{all_refs, extract_checked, kinds_named};
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

fn rust_with(configure: impl FnOnce(&mut Native)) -> Native {
    let mut native = Native::new("rust", Language::Rust);
    configure(&mut native);
    native
}

fn typescript_with(configure: impl FnOnce(&mut Native)) -> Native {
    let mut native = Native::new("typescript", Language::Typescript);
    configure(&mut native);
    native
}

fn kinds(native: &Native, source: &str, name: &str) -> Vec<NodeKind> {
    kinds_named(&extract_checked("src/test.rs", source, native), name)
}

fn reference_names(native: &Native, source: &str) -> Vec<String> {
    extract_checked("src/test.rs", source, native)
        .unresolved_references
        .into_iter()
        .map(|reference| reference.reference_name)
        .collect()
}

// Expected: a configured function type mints a Function; the trait default (an empty slice) mints none.
#[test]
fn recovery_u2_function_types_mint_functions_and_default_to_none() {
    let configured = rust_with(|n| n.functions = &["function_item"]);
    assert_eq!(kinds(&configured, "fn f() {}", "f"), [NodeKind::Function]);
    assert!(kinds(&rust_with(|_| {}), "fn f() {}", "f").is_empty());
}

// Expected: a configured class type mints a Class; the default mints none.
#[test]
fn recovery_u2_class_types_mint_classes_and_default_to_none() {
    let configured = rust_with(|n| n.classes = &["struct_item"]);
    assert_eq!(kinds(&configured, "struct S {}", "S"), [NodeKind::Class]);
    assert!(kinds(&rust_with(|_| {}), "struct S {}", "S").is_empty());
}

// Guard, covered (tree-sitter.ts:1708-1747, 2763-2791): a configured method type mints a Method inside a class-like
// owner (a trait mapped as an interface); outside one, with no receiver, the pinned extractMethod falls back to a
// Function; with no method type mapped the owner's member mints nothing.
#[test]
fn recovery_u2_method_types_mint_methods_and_default_to_none() {
    let configured = rust_with(|n| {
        n.interfaces = &["trait_item"];
        n.methods = &["function_item"];
    });
    assert_eq!(kinds(&configured, "trait T { fn m(&self) {} }", "m"), [NodeKind::Method]);
    assert_eq!(kinds(&configured, "fn m(&self) {}", "m"), [NodeKind::Function]);
    let no_methods = rust_with(|n| n.interfaces = &["trait_item"]);
    assert!(kinds(&no_methods, "trait T { fn m(&self) {} }", "m").is_empty());
}

// Expected: a configured interface type mints an Interface; the default mints none.
#[test]
fn recovery_u2_interface_types_mint_interfaces_and_default_to_none() {
    let configured = rust_with(|n| n.interfaces = &["trait_item"]);
    assert_eq!(kinds(&configured, "trait T {}", "T"), [NodeKind::Interface]);
    assert!(kinds(&rust_with(|_| {}), "trait T {}", "T").is_empty());
}

// Expected: a configured struct type mints a Struct; the default mints none.
#[test]
fn recovery_u2_struct_types_mint_structs_and_default_to_none() {
    let configured = rust_with(|n| n.structs = &["struct_item"]);
    assert_eq!(kinds(&configured, "struct S {}", "S"), [NodeKind::Struct]);
    assert!(kinds(&rust_with(|_| {}), "struct S {}", "S").is_empty());
}

// Expected: a configured union type mints a Union; the default mints none.
#[test]
fn recovery_u2_union_types_mint_unions_and_default_to_none() {
    let configured = rust_with(|n| n.unions = &["union_item"]);
    assert_eq!(kinds(&configured, "union U { a: u8 }", "U"), [NodeKind::Union]);
    assert!(kinds(&rust_with(|_| {}), "union U { a: u8 }", "U").is_empty());
}

// Expected: a configured enum type mints an Enum; the default mints none.
#[test]
fn recovery_u2_enum_types_mint_enums_and_default_to_none() {
    let configured = rust_with(|n| n.enums = &["enum_item"]);
    assert_eq!(kinds(&configured, "enum E { A }", "E"), [NodeKind::Enum]);
    assert!(kinds(&rust_with(|_| {}), "enum E { A }", "E").is_empty());
}

// Expected: a configured enum member type mints an EnumMember under its enum; the default mints none.
#[test]
fn recovery_u2_enum_member_types_mint_members_and_default_to_none() {
    let configured = rust_with(|n| {
        n.enums = &["enum_item"];
        n.members = &["enum_variant"];
    });
    assert_eq!(kinds(&configured, "enum E { A }", "A"), [NodeKind::EnumMember]);
    let no_members = rust_with(|n| n.enums = &["enum_item"]);
    assert!(kinds(&no_members, "enum E { A }", "A").is_empty());
}

// Expected: a configured type alias type mints a TypeAlias; the default mints none.
#[test]
fn recovery_u2_type_alias_types_mint_aliases_and_default_to_none() {
    let configured = rust_with(|n| n.aliases = &["type_item"]);
    assert_eq!(kinds(&configured, "type T = u8;", "T"), [NodeKind::TypeAlias]);
    assert!(kinds(&rust_with(|_| {}), "type T = u8;", "T").is_empty());
}

// Expected: a configured field type mints a Field under its struct; the struct alone mints no field.
#[test]
fn recovery_u2_field_types_mint_fields_and_default_to_none() {
    let configured = rust_with(|n| {
        n.classes = &["struct_item"];
        n.fields = &["field_declaration"];
    });
    assert_eq!(kinds(&configured, "struct S { a: u8 }", "a"), [NodeKind::Field]);
    let no_fields = rust_with(|n| n.classes = &["struct_item"]);
    assert!(kinds(&no_fields, "struct S { a: u8 }", "a").is_empty());
}

// Expected: a configured property type mints a Property under its class; the default mints none.
#[test]
fn recovery_u2_property_types_mint_properties_and_default_to_none() {
    let configured = typescript_with(|n| {
        n.classes = &["class_declaration"];
        n.properties = &["public_field_definition"];
    });
    let result = extract_checked("src/test.ts", "class C { x = 1; }", &configured);
    assert_eq!(kinds_named(&result, "x"), [NodeKind::Property]);
    let none = typescript_with(|n| n.classes = &["class_declaration"]);
    let result = extract_checked("src/test.ts", "class C { x = 1; }", &none);
    assert!(kinds_named(&result, "x").is_empty());
}

// Expected: a configured variable type mints a Variable; the default mints none.
#[test]
fn recovery_u2_variable_types_mint_variables_and_default_to_none() {
    let configured = rust_with(|n| n.variables = &["const_item"]);
    assert_eq!(kinds(&configured, "const X: u8 = 1;", "X"), [NodeKind::Variable]);
    assert!(kinds(&rust_with(|_| {}), "const X: u8 = 1;", "X").is_empty());
}

// Expected: the configured call type mints a Calls reference from its owner; an empty slice mints none.
#[test]
fn recovery_u2_call_types_mint_calls_from_the_owner_and_empty_mints_none() {
    let source = "fn f() { g(); }";
    let configured = rust_with(|n| n.functions = &["function_item"]);
    let result = extract_checked("src/test.rs", source, &configured);
    assert_eq!(all_refs(&result, EdgeKind::Calls), ["g"]);
    let none = rust_with(|n| {
        n.functions = &["function_item"];
        n.calls = &[];
    });
    let result = extract_checked("src/test.rs", source, &none);
    assert!(all_refs(&result, EdgeKind::Calls).is_empty());
}

// Expected: a configured import type mints an Import node; the default mints none.
#[test]
fn recovery_u2_import_types_mint_imports_and_default_to_none() {
    let configured = rust_with(|n| n.imports = &["use_declaration"]);
    let result = extract_checked("src/test.rs", "use std::fmt;", &configured);
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Import));
    let result = extract_checked("src/test.rs", "use std::fmt;", &rust_with(|_| {}));
    assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Import));
}

// Guard, covered (tree-sitter.ts:423-430, 2002, 7501): the pinned instantiation kinds are a fixed set, not a mapping,
// so a Rust struct expression in a body instantiates its type with no instantiation type configured.
#[test]
fn recovery_u2_instantiation_types_mint_instantiates_and_default_to_none() {
    let source = "struct S { a: u8 } fn f() { let _x = S { a: 1 }; }";
    let unconfigured = rust_with(|n| n.functions = &["function_item"]);
    let result = extract_checked("src/test.rs", source, &unconfigured);
    assert_eq!(all_refs(&result, EdgeKind::Instantiates), ["S"]);
}

/// Test-only package hook: a Rust `mod` item names its package by its name field.
struct ModPackage;
impl LanguageHooks for ModPackage {
    fn extract_package(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        node.child_by_field_name("name").map(|name| source.node_text(name).to_string())
    }
}

// Guard, covered (tree-sitter.ts:2143-2162): a root child of a configured package type, named by the package hook,
// is a Namespace; with no package type configured the same hook names nothing.
#[test]
fn recovery_u2_package_types_mint_packages_and_default_to_none() {
    let configured = rust_with(|n| {
        n.packages = &["mod_item"];
        n.hooks = Box::new(ModPackage);
    });
    assert_eq!(kinds(&configured, "mod m {}", "m"), [NodeKind::Namespace]);
    let unconfigured = rust_with(|n| n.hooks = Box::new(ModPackage));
    assert!(kinds(&unconfigured, "mod m {}", "m").is_empty());
}

// Guard, covered (tree-sitter.ts:121-215): the configured name field names the declaration; a name field the node
// lacks falls through to its first identifier child, so the function is still `f`.
#[test]
fn recovery_u2_name_field_names_the_declaration_and_a_missing_field_names_nothing() {
    let default = rust_with(|n| n.functions = &["function_item"]);
    assert_eq!(kinds(&default, "fn f() {}", "f"), [NodeKind::Function]);
    let missing = rust_with(|n| {
        n.functions = &["function_item"];
        n.name = "absent";
    });
    assert_eq!(kinds(&missing, "fn f() {}", "f"), [NodeKind::Function]);
}

// Expected: the configured body field is where a function's calls are read; a body field the node lacks reads none.
#[test]
fn recovery_u2_body_field_is_where_the_calls_of_a_function_are_read() {
    let source = "fn f() { g(); }";
    let default = rust_with(|n| n.functions = &["function_item"]);
    assert_eq!(all_refs(&extract_checked("src/test.rs", source, &default), EdgeKind::Calls), ["g"]);
    let missing = rust_with(|n| {
        n.functions = &["function_item"];
        n.body = "absent";
    });
    assert!(all_refs(&extract_checked("src/test.rs", source, &missing), EdgeKind::Calls).is_empty());
}

// Expected: the configured parameters field is read for parameter type references; a missing field reads none.
#[test]
fn recovery_u2_params_field_is_read_for_parameter_type_references() {
    let source = "fn f(a: S) {}";
    let default = rust_with(|n| n.functions = &["function_item"]);
    assert!(reference_names(&default, source).iter().any(|name| name == "S"));
    let missing = rust_with(|n| {
        n.functions = &["function_item"];
        n.params = "absent";
    });
    assert!(!reference_names(&missing, source).iter().any(|name| name == "S"));
}

// Expected: the configured return field is read for the return type reference; a missing field reads none.
#[test]
fn recovery_u2_return_field_is_read_for_the_return_type_reference() {
    let source = "fn f() -> R {}";
    let default = rust_with(|n| n.functions = &["function_item"]);
    assert!(reference_names(&default, source).iter().any(|name| name == "R"));
    let missing = rust_with(|n| {
        n.functions = &["function_item"];
        n.returns = "absent";
    });
    assert!(!reference_names(&missing, source).iter().any(|name| name == "R"));
}
