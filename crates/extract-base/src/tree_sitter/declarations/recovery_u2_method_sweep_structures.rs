// codechi:test zit
//! Recovery U2, method sweep: decisions of the pinned extractAggregate (f2b04c92 tree-sitter.ts:2921-2982),
//! extractEnum (2984-3041) and extractTsTypeAliasMembers (4623-4668) that no earlier test asserts: a struct's and
//! an enum's inheritance, an alias value that contributes no members, a member's docstring and its containment.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, node_named, refs_from};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn typescript_aliases() -> Native {
    let mut native = Native::new("typescript", Language::Typescript);
    native.aliases = &["type_alias_declaration"];
    native
}

// Guard (tree-sitter.ts:2960-2961, 8084-8103): a C# struct's base list is its inheritance, each base an extends
// reference from the struct.
#[test]
fn guard_recovery_u2_a_csharp_struct_base_list_extends_from_the_struct() {
    let mut native = Native::bound("csharp", Language::Csharp);
    native.structs = &["struct_declaration"];
    let result = extract_checked("src/test.cs", "struct P : IShape { }", &native);
    assert_eq!(refs_from(&result, "P", EdgeKind::Extends), ["IShape"]);
}

// Guard (tree-sitter.ts:3004-3005, 8084-8103): an enum's inheritance is extracted too, so a C# enum's underlying
// type in its base list is an extends reference from the enum.
#[test]
fn guard_recovery_u2_a_csharp_enum_base_list_extends_from_the_enum() {
    let mut native = Native::bound("csharp", Language::Csharp);
    native.enums = &["enum_declaration"];
    native.members = &["enum_member_declaration"];
    let result = extract_checked("src/test.cs", "enum E : byte { A }", &native);
    assert_eq!(refs_from(&result, "E", EdgeKind::Extends), ["byte"]);
}

// Guard (tree-sitter.ts:4624-4634): only an object type or an intersection's object operands contribute members,
// so an object type inside a union mints none, while the same object as the whole value does.
#[test]
fn guard_recovery_u2_an_object_type_inside_a_union_alias_contributes_no_member() {
    let union = extract_checked("src/test.ts", "type U = { a: number } | B;", &typescript_aliases());
    assert!(kinds_named(&union, "a").is_empty());
    let object = extract_checked("src/test.ts", "type U = { a: number };", &typescript_aliases());
    assert_eq!(kinds_named(&object, "a"), [NodeKind::Property]);
}

// Guard (tree-sitter.ts:4654-4660): an alias member's docstring is the comment before it.
#[test]
fn guard_recovery_u2_an_alias_member_takes_the_comment_before_it_as_its_docstring() {
    let result = extract_checked("src/test.ts", "type P = {\n  /** Doc */\n  ok: number;\n};", &typescript_aliases());
    assert_eq!(node_named(&result, "ok").and_then(|n| n.docstring.as_deref()), Some("Doc"));
}

// Guard (tree-sitter.ts:4636, 2106-2117): the alias is on the stack while its members are created, so it contains
// each member.
#[test]
fn guard_recovery_u2_an_alias_contains_its_members() {
    let result = extract_checked("src/test.ts", "type P = { ok: number };", &typescript_aliases());
    let (alias, member) = (node_named(&result, "P").expect("P"), node_named(&result, "ok").expect("ok"));
    assert!(result
        .edges
        .iter()
        .any(|e| e.kind == EdgeKind::Contains && e.source == alias.id && e.target == member.id));
}
