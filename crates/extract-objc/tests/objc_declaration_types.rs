// codechi:test rit
use extract_base::tree_sitter::extract_tree_sitter;
use extract_objc::objc::ObjcExtractor;
use shared::NodeKind;

#[test]
fn zit_named_struct_in_a_declaration_is_visited() {
    for source in ["struct Foo { int a; } foo;\n", "struct Foo { int a; } foo;\r\n"] {
        let result = extract_tree_sitter("src/decl.m", source, &ObjcExtractor::default());
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Struct && n.name == "Foo" && n.start_line == 1 && n.end_line == 1), "{:?}", result.nodes);
    }
}

#[test]
fn zit_variable_beside_named_struct_is_extracted() {
    let result = extract_tree_sitter("src/decl.m", "struct Foo { int a; } foo;\n", &ObjcExtractor::default());
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Variable && n.name == "foo" && n.start_line == 1 && n.end_line == 1), "{:?}", result.nodes);
}

#[test]
fn zit_named_typedef_struct_is_extracted() {
    let result = extract_tree_sitter("src/decl.m", "typedef struct Bar { int c; } Bar;\n", &ObjcExtractor::default());
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Struct && n.name == "Bar" && n.start_line == 1 && n.end_line == 1), "{:?}", result.nodes);
}

#[test]
fn zit_lock_path_method_is_extracted() {
    let source = "@implementation OFFileManager\n- (long)lockPath: (const char *)path\n{\n\treturn Lock(path, 1);\n}\n@end\n";
    let result = extract_tree_sitter("src/OFFileManager.m", source, &ObjcExtractor::default());
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.name == "lockPath:" && n.start_line == 2 && n.end_line == 5), "{:?}", result.nodes);
}

#[test]
fn zit_unnamed_declaration_types_take_the_first_variable_name() {
    let source = "static struct { Class isa; } placeholder;\nunion { int i; float f; } u1, u2;\nenum { ModeA, ModeB } mode;\n";
    for source in [source.to_string(), source.replace('\n', "\r\n")] {
        let result = extract_tree_sitter("src/decl.m", &source, &ObjcExtractor::default());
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
            assert!(result.nodes.iter().any(|n| n.kind == kind && n.name == name && n.qualified_name == qualified), "missing {kind:?} {qualified}: {:?}", result.nodes);
        }
    }
}

#[test]
fn zit_declaration_comment_documents_unnamed_type_and_variable() {
    let source = "/** The shared cache. */\nstatic struct { int hits; } cache;\n";
    let result = extract_tree_sitter("src/cache.m", source, &ObjcExtractor::default());
    for kind in [NodeKind::Struct, NodeKind::Variable] {
        assert!(result.nodes.iter().any(|n| n.kind == kind && n.name == "cache" && n.docstring.as_deref() == Some("The shared cache.")), "{:?}", result.nodes);
    }
}

#[test]
fn zit_unnamed_type_in_method_body_uses_variable_name() {
    let source = "@implementation Widget\n- (void)spin {\n  struct { int z; } local;\n  local.z = 1;\n}\n@end\n";
    let result = extract_tree_sitter("src/Widget.m", source, &ObjcExtractor::default());
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Struct && n.qualified_name == "Widget::spin::local"), "{:?}", result.nodes);
}

#[test]
fn zit_macro_guarded_typedef_keeps_enum_members_and_class() {
    let source = "OF_ASSUME_NONNULL_BEGIN\n\ntypedef enum {\n\tOFZIPArchiveEntryCompressionMethodNone = 0,\n\tOFZIPArchiveEntryCompressionMethodDeflate = 8\n} OFZIPArchiveEntryCompressionMethod;\n\n@interface OFZIPArchiveEntry: OFObject\n@end\n\nOF_ASSUME_NONNULL_END\n";
    for source in [source.to_string(), source.replace('\n', "\r\n")] {
        let result = extract_tree_sitter("src/OFZIPArchiveEntry.h", &source, &ObjcExtractor::default());
        for (kind, qualified) in [
            (NodeKind::Enum, "OFZIPArchiveEntryCompressionMethod"),
            (NodeKind::EnumMember, "OFZIPArchiveEntryCompressionMethod::OFZIPArchiveEntryCompressionMethodNone"),
            (NodeKind::EnumMember, "OFZIPArchiveEntryCompressionMethod::OFZIPArchiveEntryCompressionMethodDeflate"),
            (NodeKind::Class, "OFZIPArchiveEntry"),
        ] {
            assert!(result.nodes.iter().any(|n| n.kind == kind && n.qualified_name == qualified), "missing {qualified}: {:?}", result.nodes);
        }
    }
}

#[test]
fn zit_unnamed_struct_with_unparseable_member_is_still_walked() {
    let source = "static struct {\n    _Atomic(int) installedState;\n    atomic_bool isEnabled;\n} g_state;\n";
    let result = extract_tree_sitter("src/Monitor.m", source, &ObjcExtractor::default());
    for kind in [NodeKind::Struct, NodeKind::Variable] {
        assert!(result.nodes.iter().any(|n| n.kind == kind && n.name == "g_state"), "{:?}", result.nodes);
    }
}

#[test]
fn zit_named_static_struct_inside_a_declaration_is_extracted() {
    let source = "static struct Lock {\n\tid object;\n\tint count;\n} *locks = NULL;\n";
    let result = extract_tree_sitter("src/runtime/synchronized.m", source, &ObjcExtractor::default());
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Struct && n.name == "Lock" && n.file_path == "src/runtime/synchronized.m" && n.start_line == 1 && n.end_line == 4), "{:?}", result.nodes);
}
