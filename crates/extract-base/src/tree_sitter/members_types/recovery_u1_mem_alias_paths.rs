// codechi:test zit
//! Recovery U1, alias paths: the struct, union, enum and interface branches of the pinned `extractTypeAlias`
//! (tree-sitter.ts:4431-4575) and its member-reference ownership, asserted through the entry point with each
//! language's own grammar. Hooks here are test-only configurations of interfaces the walker already has.

use super::native_fixture::{ExportAncestor, Native};
use super::observe::{extract_checked, kinds_named, node_named, refs_from};
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::WalkerOptions;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// A TypeScript alias whose value is an object type resolves to the configured aggregate kind. The alias has no
/// `type` field, so the pinned walk must find the aggregate child by the configured struct or union types.
struct TsObjectAlias(NodeKind);

impl LanguageHooks for TsObjectAlias {
    fn type_alias_kind(&self, node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        (node.child_by_field_name("value")?.kind() == "object_type").then_some(self.0)
    }
}

/// C typedefs resolve by their `type` field: a union specifier to a union, an enum specifier to an enum.
struct CAliasByType;

impl LanguageHooks for CAliasByType {
    fn type_alias_kind(&self, node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        match node.child_by_field_name("type")?.kind() {
            "union_specifier" => Some(NodeKind::Union),
            "enum_specifier" => Some(NodeKind::Enum),
            _ => None,
        }
    }
}

/// `CAliasByType`, plus a `resolveBody` hook that answers an enum specifier's `body` field whatever field is asked.
struct CEnumResolvedBody;

impl LanguageHooks for CEnumResolvedBody {
    fn type_alias_kind(&self, node: Node, source: &WalkSource<'_>) -> Option<NodeKind> {
        CAliasByType.type_alias_kind(node, source)
    }
    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        node.child_by_field_name("body").filter(|_| node.kind() == "enum_specifier")
    }
}

/// A Go type spec whose `type` field is an interface type resolves to an interface.
struct GoInterfaceAlias;

impl LanguageHooks for GoInterfaceAlias {
    fn type_alias_kind(&self, node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        (node.child_by_field_name("type")?.kind() == "interface_type").then_some(NodeKind::Interface)
    }
}

fn trait_interfaces() -> WalkerOptions {
    WalkerOptions { interface_kind: Some(NodeKind::Trait), ..WalkerOptions::default() }
}

fn ts_object_alias(kind: NodeKind) -> Native {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    native.properties = &["property_signature"];
    native.hooks = Box::new(TsObjectAlias(kind));
    native
}

fn c_enum_alias() -> Native {
    let mut native = Native::new("c", Language::C);
    native.aliases = &["type_definition"];
    native.enums = &["enum_specifier"];
    native.members = &["enumerator"];
    native.hooks = Box::new(CAliasByType);
    native
}

fn go_interface_alias() -> Native {
    let mut native = Native::new("go", Language::Go);
    native.aliases = &["type_spec"];
    native.hooks = Box::new(GoInterfaceAlias);
    native
}

/// Pinned (tree-sitter.ts:4449-4475): with no `type` field, a struct alias finds its first child of a configured
/// struct type and visits that child's body children under the struct.
#[test]
fn recovery_u1_typescript_struct_alias_without_a_type_field_finds_its_struct_typed_child() {
    let mut native = ts_object_alias(NodeKind::Struct);
    native.structs = &["object_type"];
    let result = extract_checked("src/test.ts", "type P = { ok: number };", &native);
    assert_eq!(kinds_named(&result, "P"), [NodeKind::Struct]);
    assert_eq!(kinds_named(&result, "ok"), [NodeKind::Property]);
}

/// Pinned (tree-sitter.ts:4451-4453): a union alias searches the configured union types for its aggregate child.
#[test]
fn recovery_u1_typescript_union_alias_without_a_type_field_finds_its_union_typed_child() {
    let mut native = ts_object_alias(NodeKind::Union);
    native.unions = &["object_type"];
    let result = extract_checked("src/test.ts", "type P = { ok: number };", &native);
    assert_eq!(kinds_named(&result, "P"), [NodeKind::Union]);
    assert_eq!(kinds_named(&result, "ok"), [NodeKind::Property]);
}

/// Pinned (tree-sitter.ts:4451-4453): a union alias never searches the struct types, so with the object type listed
/// only as a struct the union finds no child, visits no body, and still returns handled.
#[test]
fn guard_u1_typescript_union_alias_does_not_search_the_struct_types() {
    let mut native = ts_object_alias(NodeKind::Union);
    native.structs = &["object_type"];
    let result = extract_checked("src/test.ts", "type P = { ok: number };", &native);
    assert_eq!(kinds_named(&result, "P"), [NodeKind::Union]);
    assert!(kinds_named(&result, "ok").is_empty());
}

/// Pinned (tree-sitter.ts:4449, 4472-4475): a C union typedef takes its aggregate from the `type` field, and that
/// specifier's configured `body` is walked, so a struct declared inside it is contained by the union.
#[test]
fn recovery_u1_c_typedef_union_alias_walks_the_body_of_its_type_field() {
    let mut native = Native::new("c", Language::C);
    native.aliases = &["type_definition"];
    native.structs = &["struct_specifier"];
    native.hooks = Box::new(CAliasByType);
    let result = extract_checked("src/test.c", "typedef union { struct In { int a; } s; } U;", &native);
    assert_eq!(kinds_named(&result, "U"), [NodeKind::Union]);
    assert_eq!(kinds_named(&result, "In"), [NodeKind::Struct]);
    let union = node_named(&result, "U").map(|n| n.id.clone()).unwrap_or_default();
    let inner = node_named(&result, "In").map(|n| n.id.clone()).unwrap_or_default();
    assert!(result
        .edges
        .iter()
        .any(|e| e.kind == EdgeKind::Contains && e.source == union && e.target == inner));
}

/// Pinned (tree-sitter.ts:4490-4491): the enum body is the `resolveBody` hook's answer before the configured body
/// field, so with a configured field the specifier lacks, the hook's body still yields every member.
#[test]
fn recovery_u1_c_enum_alias_body_comes_from_the_resolve_body_hook_before_the_configured_field() {
    let mut native = c_enum_alias();
    native.body = "absent_body_field";
    native.hooks = Box::new(CEnumResolvedBody);
    let result = extract_checked("src/test.c", "typedef enum { A, B } Color;", &native);
    assert_eq!(kinds_named(&result, "A"), [NodeKind::EnumMember]);
    assert_eq!(kinds_named(&result, "B"), [NodeKind::EnumMember]);
}

/// Pinned (tree-sitter.ts:4490-4492): with no hook answer and no configured body field, the enum has no body and no
/// member is visited, though the enumerators are in the tree.
#[test]
fn recovery_u1_c_enum_alias_with_no_configured_body_visits_no_members() {
    let mut native = c_enum_alias();
    native.body = "absent_body_field";
    let result = extract_checked("src/test.c", "typedef enum { A, B } Color;", &native);
    assert_eq!(kinds_named(&result, "Color"), [NodeKind::Enum]);
    assert!(result.nodes.iter().all(|n| n.kind != NodeKind::EnumMember));
}

/// Pinned (tree-sitter.ts:4494-4501): a body child that is not a configured member type is visited as an ordinary
/// node under the enum, so a call in an enumerator's value is the enum's call.
#[test]
fn recovery_u1_c_enum_alias_body_child_that_is_not_a_member_is_visited_under_the_enum() {
    let mut native = c_enum_alias();
    native.members = &[];
    let result = extract_checked("src/test.c", "typedef enum { A = SIZE(1) } E;", &native);
    assert_eq!(kinds_named(&result, "E"), [NodeKind::Enum]);
    assert!(result.nodes.iter().all(|n| n.kind != NodeKind::EnumMember));
    assert_eq!(refs_from(&result, "E", EdgeKind::Calls), ["SIZE"]);
}

/// Pinned (tree-sitter.ts:4510): a configured interface kind replaces the interface default on the alias path.
#[test]
fn recovery_u1_go_interface_alias_takes_the_configured_interface_kind() {
    let mut native = go_interface_alias();
    native.walker_options = trait_interfaces;
    let result = extract_checked("src/test.go", "package p\n\ntype I interface { M() }\n", &native);
    assert_eq!(kinds_named(&result, "I"), [NodeKind::Trait]);
}

/// Pinned (tree-sitter.ts:4514-4515, 7983-7999): the `type` child supplies inheritance, so an embedded interface is
/// an extends of the interface.
#[test]
fn recovery_u1_go_interface_alias_embedded_interface_is_an_extends_of_the_interface() {
    let result = extract_checked(
        "src/test.go",
        "package p\n\ntype I interface { Reader; M() }\n",
        &go_interface_alias(),
    );
    assert_eq!(refs_from(&result, "I", EdgeKind::Extends), ["Reader"]);
}

/// Pinned (tree-sitter.ts:4519-4523): the interface alias returns handled, so its method elements are minted once by
/// the interface-method pass and never again by the children walk, even with method elements configured as methods.
#[test]
fn recovery_u1_go_interface_alias_is_handled_so_its_method_elements_are_minted_once() {
    let mut native = go_interface_alias();
    native.methods = &["method_elem"];
    let result = extract_checked("src/test.go", "package p\n\ntype I interface { M() }\n", &native);
    assert_eq!(kinds_named(&result, "M"), [NodeKind::Method]);
}

/// Pinned (tree-sitter.ts:4438, 4529-4538): the alias carries the export hook's answer, true or false.
#[test]
fn guard_u1_typescript_alias_export_flag_comes_from_the_export_hook() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    native.metadata = Box::new(ExportAncestor);
    let result = extract_checked("src/test.ts", "export type A = Foo; type B = Bar;", &native);
    assert_eq!(node_named(&result, "A").map(|n| n.is_exported), Some(Some(true)));
    assert_eq!(node_named(&result, "B").map(|n| n.is_exported), Some(Some(false)));
}

/// Pinned (tree-sitter.ts:4546-4556, 4666): the alias references its value's types, and then each member's type
/// again, both from the alias; the member itself references nothing.
#[test]
fn recovery_u1_typescript_alias_member_type_is_referenced_by_the_alias_from_the_value_and_from_the_member() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    native.properties = &["property_signature"];
    let result = extract_checked("src/test.ts", "type Props = { m: Foo };", &native);
    assert_eq!(refs_from(&result, "Props", EdgeKind::References), ["Foo", "Foo"]);
    assert_eq!(kinds_named(&result, "m"), [NodeKind::Property]);
    assert!(refs_from(&result, "m", EdgeKind::References).is_empty());
}
