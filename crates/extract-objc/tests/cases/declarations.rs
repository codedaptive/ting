use crate::*;

#[test]
fn a_declaration_defines_both_struct_and_variable() {
    for source in ["struct Foo { int a; } foo;\n", "struct Foo { int a; } foo;\r\n"] {
        let result = extract_tree_sitter("src/decl.m", source, &ObjcExtractor);
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Variable && n.name == "foo"));
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.kind == NodeKind::Struct && n.name == "Foo" && n.start_line == 1 && n.end_line == 1),
            "{:?}",
            result.nodes
        );
    }
}

#[test]
fn unnamed_declaration_types_take_the_first_variable_name() {
    let source =
        "static struct { Class isa; } placeholder;\nunion { int i; float f; } u1, u2;\nenum { ModeA, ModeB } mode;\n";
    for source in [source.to_string(), source.replace('\n', "\r\n")] {
        let result = extract_tree_sitter("src/decl.m", &source, &ObjcExtractor);
        for (kind, name, qualified) in [
            (NodeKind::Struct, "placeholder", "placeholder"),
            (NodeKind::Union, "u1", "u1"),
            (NodeKind::Variable, "placeholder", "placeholder"),
            (NodeKind::Variable, "u1", "u1"),
            (NodeKind::Variable, "u2", "u2"),
            (NodeKind::Enum, "mode", "mode"),
            (NodeKind::EnumMember, "ModeA", "mode::ModeA"),
            (NodeKind::EnumMember, "ModeB", "mode::ModeB"),
            (NodeKind::Variable, "mode", "mode"),
        ] {
            assert!(
                result.nodes.iter().any(|n| n.kind == kind && n.name == name && n.qualified_name == qualified),
                "missing {kind:?} {qualified}: {:?}",
                result.nodes
            );
        }
    }
}

#[test]
fn unnamed_type_in_method_body_uses_variable_name() {
    let source = "@implementation Widget\n- (void)spin {\n  struct { int z; } local;\n  local.z = 1;\n}\n@end\n";
    let result = extract_tree_sitter("src/Widget.m", source, &ObjcExtractor);
    assert!(
        result.nodes.iter().any(|n| n.kind == NodeKind::Struct && n.qualified_name == "Widget::spin::local"),
        "{:?}",
        result.nodes
    );
}

#[test]
fn macro_guarded_typedef_keeps_enum_members_and_class() {
    let source = "OF_ASSUME_NONNULL_BEGIN\n\ntypedef enum {\n\tOFZIPArchiveEntryCompressionMethodNone = 0,\n\tOFZIPArchiveEntryCompressionMethodDeflate = 8\n} OFZIPArchiveEntryCompressionMethod;\n\n@interface OFZIPArchiveEntry: OFObject\n@end\n\nOF_ASSUME_NONNULL_END\n";
    for source in [source.to_string(), source.replace('\n', "\r\n")] {
        let result = extract_tree_sitter("src/OFZIPArchiveEntry.h", &source, &ObjcExtractor);
        for (kind, qualified) in [
            (NodeKind::Enum, "OFZIPArchiveEntryCompressionMethod"),
            (NodeKind::EnumMember, "OFZIPArchiveEntryCompressionMethod::OFZIPArchiveEntryCompressionMethodNone"),
            (NodeKind::EnumMember, "OFZIPArchiveEntryCompressionMethod::OFZIPArchiveEntryCompressionMethodDeflate"),
            (NodeKind::Class, "OFZIPArchiveEntry"),
        ] {
            assert!(
                result.nodes.iter().any(|n| n.kind == kind && n.qualified_name == qualified),
                "missing {qualified}: {:?}",
                result.nodes
            );
        }
    }
}

#[test]
fn unnamed_struct_with_unparseable_member_is_still_walked() {
    let source = "static struct {\n    _Atomic(int) installedState;\n    atomic_bool isEnabled;\n} g_state;\n";
    let result = extract_tree_sitter("src/Monitor.m", source, &ObjcExtractor);
    for kind in [NodeKind::Struct, NodeKind::Variable] {
        assert!(result.nodes.iter().any(|n| n.kind == kind && n.name == "g_state"), "{:?}", result.nodes);
    }
}

#[test]
fn named_static_struct_inside_a_declaration_is_extracted() {
    let source = "static struct Lock {\n\tid object;\n\tint count;\n} *locks = NULL;\n";
    let result = extract_tree_sitter("src/runtime/synchronized.m", source, &ObjcExtractor);
    assert!(
        result.nodes.iter().any(|n| n.kind == NodeKind::Struct
            && n.name == "Lock"
            && n.file_path == "src/runtime/synchronized.m"
            && n.start_line == 1
            && n.end_line == 4),
        "{:?}",
        result.nodes
    );
}

#[test]
fn struct_member_types_emit_unresolved_references() {
    let source = "#import \"Types.h\"\nstruct server {\n    pause_event pauses[3];\n    struct client *current;\n    enum Color color;\n    value in_union;\n    MyInt count;\n    NSString *name;\n    pause_event (*callback)(MyInt);\n    int port;\n    char *text;\n};\n";
    let result = extract_tree_sitter("Server.h", source, &ObjcExtractor);
    let server = result.nodes.iter().find(|n| n.kind == NodeKind::Struct && n.name == "server").unwrap();
    for (name, line) in [
        ("pause_event", 3),
        ("client", 4),
        ("Color", 5),
        ("value", 6),
        ("MyInt", 7),
        ("NSString", 8),
        ("pause_event", 9),
        ("MyInt", 9),
    ] {
        assert!(
            result.unresolved_references.iter().any(|r| r.from_node_id == server.id
                && r.reference_kind == ReferenceKind::Edge(EdgeKind::References)
                && r.reference_name == name
                && r.line == line),
            "missing {name} on line {line}: {:?}",
            result.unresolved_references
        );
    }
    assert!(!result
        .unresolved_references
        .iter()
        .any(|r| r.from_node_id == server.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::Extends)));
}

#[test]
fn typedef_alias_emits_reference_to_its_named_struct() {
    let source = "struct server { int port; };\ntypedef struct server Server;\n";
    let result = extract_tree_sitter("Server.h", source, &ObjcExtractor);
    let alias = result.nodes.iter().find(|n| n.kind == NodeKind::TypeAlias && n.name == "Server").unwrap();
    assert!(
        result.unresolved_references.iter().any(|r| r.from_node_id == alias.id
            && r.reference_kind == ReferenceKind::Edge(EdgeKind::References)
            && r.reference_name == "server"
            && r.line == 2),
        "{:?}",
        result.unresolved_references
    );
}
