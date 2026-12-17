// codechi:test rit
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;
use crate::tree_sitter::WalkSource;

#[test]
fn u1_sibling_extract_resolved_alias() {
    let result = run("go", Language::Go, "package x; type Container struct { X Custom }");
    let node = result.nodes.iter().find(|n| n.name == "Container").expect("declared symbol");
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == node.id && r.reference_name == "Custom"));
}

#[test]
fn u3_ccpp_alias_typedef_struct_owns_its_member_type_reference() {
    use super::native_fixture::Native;
    use crate::tree_sitter::{extract_tree_sitter, LanguageHooks};
    use ::shared::{EdgeKind, NodeKind, ReferenceKind};
    struct StructTypedef;
    impl LanguageHooks for StructTypedef {
        fn type_alias_kind(&self, node: ::tree_sitter::Node, _: &WalkSource<'_>) -> Option<NodeKind> {
            node.child_by_field_name("type")
                .filter(|child| child.kind() == "struct_specifier" && child.child_by_field_name("body").is_some())
                .map(|_| NodeKind::Struct)
        }
    }
    let native = Native { aliases: &["type_definition"], structs: &["struct_specifier"], name: "declarator", hooks: Box::new(StructTypedef), ..Native::new("c", Language::C) };
    let result = extract_tree_sitter("aliases.c", "typedef struct Wrapped { Item *item; } Wrapped;\n", &native);
    let owner = result.nodes.iter().find(|n| n.name == "Wrapped" && n.kind == NodeKind::Struct).expect("Wrapped struct");
    let refs: Vec<_> = result.unresolved_references.iter()
        .filter(|r| r.from_node_id == owner.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .map(|r| (r.reference_name.as_str(), r.line, r.column)).collect();
    assert_eq!(refs, [("Item", 1, 25)]);
}
