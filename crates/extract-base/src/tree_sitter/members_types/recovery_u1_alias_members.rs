// codechi:test zit
//! Recovery U1, alias ownership: the resolved struct, interface and enum aliases of the pinned alias extractor and the
//! Go and Rust alias reference rules, asserted through the entry point with each language's own grammar.

use super::native_fixture::{Native, RustVisibility};
use super::observe::{all_refs, extract_checked, kinds_named, node_named, refs_from};
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::Visibility;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// Go aliases resolve to a struct or interface by the kind of their `type` field, as the pinned alias hook does.
struct GoAliasKinds;

impl LanguageHooks for GoAliasKinds {
    fn type_alias_kind(&self, node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        match node.child_by_field_name("type")?.kind() {
            "struct_type" => Some(NodeKind::Struct),
            "interface_type" => Some(NodeKind::Interface),
            _ => None,
        }
    }
}

/// A C typedef of an enum resolves to an enum, as the pinned alias hook does.
struct CAliasKinds;

impl LanguageHooks for CAliasKinds {
    fn type_alias_kind(&self, node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        match node.child_by_field_name("type")?.kind() {
            "enum_specifier" => Some(NodeKind::Enum),
            _ => None,
        }
    }
}

fn go_aliases() -> Native {
    let mut native = Native::new("go", Language::Go);
    native.aliases = &["type_spec", "type_alias"];
    native.hooks = Box::new(GoAliasKinds);
    native
}

#[test]
fn recovery_u1_go_interface_alias_is_an_interface_node() {
    let result = extract_checked(
        "src/test.go",
        "package p\n\ntype I interface { M(a Foo) Bar }\n",
        &go_aliases(),
    );
    assert_eq!(kinds_named(&result, "I"), [NodeKind::Interface]);
}

#[test]
fn recovery_u1_go_struct_alias_is_a_struct_node() {
    let result = extract_checked("src/test.go", "package p\n\ntype S struct { x int }\n", &go_aliases());
    assert_eq!(kinds_named(&result, "S"), [NodeKind::Struct]);
}

#[test]
fn recovery_u1_go_struct_field_type_references_its_declared_field_types() {
    let result = extract_checked("src/test.go", "package p\n\ntype S struct { Peer *Other }\n", &go_aliases());
    assert_eq!(refs_from(&result, "S", EdgeKind::References), ["Other"]);
}

#[test]
fn recovery_u1_go_struct_field_type_excludes_the_declared_name() {
    let result = extract_checked("src/test.go", "package p\n\ntype node struct { next *node }\n", &go_aliases());
    assert!(refs_from(&result, "node", EdgeKind::References).is_empty());
}

#[test]
fn recovery_u1_go_embedded_struct_type_mints_no_references_on_its_aggregate() {
    let result = extract_checked("src/test.go", "package p\n\ntype S struct { Base }\n", &go_aliases());
    assert!(refs_from(&result, "S", EdgeKind::References).is_empty());
}

#[test]
fn recovery_u1_go_alias_qualified_type_references_the_selected_name() {
    let result = extract_checked("src/test.go", "package p\n\ntype Id = pkg.Event\n", &go_aliases());
    assert_eq!(refs_from(&result, "Id", EdgeKind::References), ["Event"]);
}

#[test]
fn recovery_u1_go_alias_excludes_its_own_name_and_predeclared_types() {
    let result = extract_checked(
        "src/test.go",
        "package p\n\ntype stateFn func(*Lexer) stateFn\n",
        &go_aliases(),
    );
    assert_eq!(refs_from(&result, "stateFn", EdgeKind::References), ["Lexer"]);
}

#[test]
fn recovery_u1_c_typedef_enum_members_are_enum_member_nodes() {
    let mut native = Native::new("c", Language::C);
    native.aliases = &["type_definition"];
    native.enums = &["enum_specifier"];
    native.members = &["enumerator"];
    native.hooks = Box::new(CAliasKinds);
    let result = extract_checked("src/test.c", "typedef enum { A, B } Color;", &native);
    assert_eq!(kinds_named(&result, "A"), [NodeKind::EnumMember]);
    assert_eq!(kinds_named(&result, "B"), [NodeKind::EnumMember]);
}

#[test]
fn recovery_u1_rust_private_alias_carries_private_visibility() {
    let mut native = Native::new("rust", Language::Rust);
    native.aliases = &["type_item"];
    native.metadata = Box::new(RustVisibility);
    let result = extract_checked("src/test.rs", "type Id = u32;", &native);
    assert_eq!(
        node_named(&result, "Id").map(|n| matches!(n.visibility, Some(Visibility::Private))),
        Some(true)
    );
}

#[test]
fn recovery_u1_go_interface_embedded_element_mints_no_method() {
    let result = extract_checked("src/test.go", "package p\n\ntype I interface { Reader }\n", &go_aliases());
    assert!(kinds_named(&result, "Reader").is_empty());
}

/// Pinned `extractTypeAlias` (tree-sitter.ts:4432-4480): a struct alias mints its one aggregate, visits the body, and
/// no second node of the same name comes from the inner struct.
#[test]
fn recovery_u1_go_struct_alias_mints_one_aggregate_and_no_inner_duplicate() {
    let result = extract_checked("src/test.go", "package p\n\ntype S struct { x int }\n", &go_aliases());
    let kinds: Vec<NodeKind> = result.nodes.iter().filter(|n| n.name == "S").map(|n| n.kind).collect();
    assert_eq!(kinds, [NodeKind::Struct]);
}

/// Pinned: the consumed struct returns true only for itself, so the following declaration is resolved on its own.
#[test]
fn recovery_u1_go_struct_alias_does_not_swallow_the_following_struct() {
    let result = extract_checked(
        "src/test.go",
        "package p\n\ntype S struct { x int }\ntype T struct { y int }\n",
        &go_aliases(),
    );
    assert_eq!(kinds_named(&result, "S"), [NodeKind::Struct]);
    assert_eq!(kinds_named(&result, "T"), [NodeKind::Struct]);
}

/// Pinned: a non-aggregate alias returns false from extractTypeAlias and continues as an ordinary alias, whose
/// type reference is still extracted after a consumed struct.
#[test]
fn recovery_u1_go_struct_alias_is_followed_by_an_ordinary_alias_that_continues() {
    let result = extract_checked(
        "src/test.go",
        "package p\n\ntype S struct { x int }\ntype Id = Foo\n",
        &go_aliases(),
    );
    assert_eq!(kinds_named(&result, "Id").len(), 1);
    assert_eq!(refs_from(&result, "Id", EdgeKind::References), ["Foo"]);
}

/// Test-only name hook: a type spec or alias answers the anonymous marker the pinned alias walk checks for.
struct AnonymousAlias;

impl LanguageHooks for AnonymousAlias {
    fn resolve_name(&self, node: Node, _source: &WalkSource<'_>) -> Option<String> {
        matches!(node.kind(), "type_spec" | "type_alias").then(|| "<anonymous>".to_string())
    }
}

/// Test-only hooks: the Go struct, the Go interface and the C enum named `S`, `I` and `Color` recover to an empty
/// name, so their nodes cannot be created. Other names pass through unchanged.
struct BlankCreatedName;

impl LanguageHooks for BlankCreatedName {
    fn type_alias_kind(&self, node: Node, source: &WalkSource<'_>) -> Option<NodeKind> {
        GoAliasKinds.type_alias_kind(node, source).or_else(|| CAliasKinds.type_alias_kind(node, source))
    }
    fn recover_mangled_name(&self, name: String) -> String {
        if matches!(name.as_str(), "S" | "I" | "Color") { String::new() } else { name }
    }
}

fn c_enum_aliases() -> Native {
    let mut native = Native::new("c", Language::C);
    native.aliases = &["type_definition"];
    native.enums = &["enum_specifier"];
    native.members = &["enumerator"];
    native.hooks = Box::new(CAliasKinds);
    native
}

/// Pinned `extractTypeAlias` (tree-sitter.ts:4436): an anonymous alias returns false before any node is minted, so it
/// mints no node and emits no alias reference.
#[test]
fn recovery_u1_go_anonymous_alias_mints_no_node_and_emits_no_reference() {
    let mut native = go_aliases();
    native.hooks = Box::new(AnonymousAlias);
    let result = extract_checked("src/test.go", "package p\n\ntype Id = Foo\n", &native);
    assert!(result.nodes.iter().all(|n| n.name != "<anonymous>"));
    assert!(all_refs(&result, EdgeKind::References).is_empty());
}

/// Pinned `extractTypeAlias` (tree-sitter.ts:4438): with no export hook the export flag is absent, not false.
#[test]
fn recovery_u1_go_struct_alias_has_no_export_flag_without_an_export_hook() {
    let result = extract_checked("src/test.go", "package p\n\ntype S struct { x int }\n", &go_aliases());
    assert_eq!(node_named(&result, "S").map(|n| n.is_exported), Some(None));
}

/// Pinned `extractTypeAlias` (tree-sitter.ts:4446): a failed aggregate creation still returns handled, so the struct
/// emits no node and no field-type reference, and the following struct is extracted on its own.
#[test]
fn recovery_u1_go_failed_struct_aggregate_emits_no_node_and_no_reference() {
    let mut native = go_aliases();
    native.hooks = Box::new(BlankCreatedName);
    let result = extract_checked(
        "src/test.go",
        "package p\n\ntype S struct { Peer *Other }\ntype T struct { y int }\n",
        &native,
    );
    assert!(kinds_named(&result, "S").is_empty());
    assert_eq!(kinds_named(&result, "T"), [NodeKind::Struct]);
    assert!(all_refs(&result, EdgeKind::References).is_empty());
}

/// Pinned `extractTypeAlias` (tree-sitter.ts:4484): a failed enum creation returns handled, so its members are never
/// visited.
#[test]
fn recovery_u1_c_failed_enum_creation_visits_no_members() {
    let mut native = c_enum_aliases();
    native.hooks = Box::new(BlankCreatedName);
    let result = extract_checked("src/test.c", "typedef enum { A, B } Color;", &native);
    assert!(kinds_named(&result, "A").is_empty());
    assert!(kinds_named(&result, "B").is_empty());
}

/// Pinned `extractTypeAlias` (tree-sitter.ts:4512, 4523): a failed interface creation returns handled, so its methods
/// are not extracted.
#[test]
fn recovery_u1_go_failed_interface_creation_extracts_no_methods() {
    let mut native = go_aliases();
    native.hooks = Box::new(BlankCreatedName);
    let result = extract_checked("src/test.go", "package p\n\ntype I interface { M(a Foo) Bar }\n", &native);
    assert!(kinds_named(&result, "M").is_empty());
}

/// Pinned `extractTypeAlias` enum path (tree-sitter.ts:4497, 4506): each enumerator is a member and the enum is minted
/// once, because the alias returns handled.
#[test]
fn recovery_u1_c_enum_alias_mints_one_enum_and_each_member_once() {
    let result = extract_checked("src/test.c", "typedef enum { A, B } Color;", &c_enum_aliases());
    assert_eq!(kinds_named(&result, "Color"), [NodeKind::Enum]);
    assert_eq!(kinds_named(&result, "A"), [NodeKind::EnumMember]);
    assert_eq!(kinds_named(&result, "B"), [NodeKind::EnumMember]);
}

/// Pinned `extractTypeAlias` (tree-sitter.ts:4492): only a present enum body is visited, so a body-less enum mints no
/// member.
#[test]
fn recovery_u1_c_enum_alias_without_a_body_mints_no_member() {
    let result = extract_checked("src/test.c", "typedef enum Color Color;", &c_enum_aliases());
    assert_eq!(kinds_named(&result, "Color"), [NodeKind::Enum]);
    assert!(result.nodes.iter().all(|n| n.kind != NodeKind::EnumMember));
}

/// Pinned `extractTypeAlias` (tree-sitter.ts:4473-4475): each struct body child is visited, so a configured field kind
/// mints its node under the aggregate.
#[test]
fn recovery_u1_go_struct_alias_visits_each_body_child() {
    let mut native = go_aliases();
    native.fields = &["field_declaration"];
    let result = extract_checked("src/test.go", "package p\n\ntype S struct { x int }\n", &native);
    assert_eq!(kinds_named(&result, "x"), [NodeKind::Field]);
}
