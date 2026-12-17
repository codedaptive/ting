// codechi:test rit
use extract_base::tree_sitter::extract_tree_sitter;
use extract_objc::objc::ObjcExtractor;
use shared::{EdgeKind, NodeKind, ReferenceKind};

#[test]
fn zit_struct_member_types_emit_unresolved_references() {
    let source = "#import \"Types.h\"\nstruct server {\n    pause_event pauses[3];\n    struct client *current;\n    enum Color color;\n    value in_union;\n    MyInt count;\n    NSString *name;\n    pause_event (*callback)(MyInt);\n    int port;\n    char *text;\n};\n";
    let result = extract_tree_sitter("Server.h", source, &ObjcExtractor::default());
    let server = result.nodes.iter().find(|n| n.kind == NodeKind::Struct && n.name == "server").unwrap();
    for (name, line) in [("pause_event", 3), ("client", 4), ("Color", 5), ("value", 6), ("MyInt", 7), ("NSString", 8), ("pause_event", 9), ("MyInt", 9)] {
        assert!(result.unresolved_references.iter().any(|r| r.from_node_id == server.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::References) && r.reference_name == name && r.line == line), "missing {name} on line {line}: {:?}", result.unresolved_references);
    }
    assert!(!result.unresolved_references.iter().any(|r| r.from_node_id == server.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::Extends)));
}

#[test]
fn zit_typedef_alias_emits_reference_to_its_named_struct() {
    let source = "struct server { int port; };\ntypedef struct server Server;\n";
    let result = extract_tree_sitter("Server.h", source, &ObjcExtractor::default());
    let alias = result.nodes.iter().find(|n| n.kind == NodeKind::TypeAlias && n.name == "Server").unwrap();
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == alias.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::References) && r.reference_name == "server" && r.line == 2), "{:?}", result.unresolved_references);
}
