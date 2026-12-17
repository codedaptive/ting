// codechi:test rit
use extract_base::tree_sitter::extract_tree_sitter;
use extract_objc::objc::ObjcExtractor;
use shared::{EdgeKind, Language, NodeKind, ReferenceKind};

#[test]
fn zit_selectors_and_static_class_methods() {
    let source = "@implementation Widget\n- (void)greet {}\n- (void)doThing:(id)x {}\n+ (void)doThing:(id)x with:(id)y {}\n@end\n";
    let result = extract_tree_sitter("Widget.m", source, &ObjcExtractor::default());
    for (name, line) in [("greet", 2), ("doThing:", 3), ("doThing:with:", 4)] {
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.name == name && n.start_line == line && n.end_line == line && n.language == Language::Objc), "missing method {name}: {:?}", result.nodes);
    }
    let class_method = result.nodes.iter().find(|n| n.kind == NodeKind::Method && n.name == "doThing:with:").unwrap();
    assert_eq!(class_method.is_static, Some(true));
}

#[test]
fn zit_interface_and_implementation_share_the_class_scope() {
    let source = "@interface Widget : NSObject\n@end\n@implementation Widget\n- (void)greet {}\n@end\n";
    let result = extract_tree_sitter("Widget.m", source, &ObjcExtractor::default());
    let classes: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Class && n.name == "Widget").collect();
    assert_eq!(classes.len(), 1);
    let method = result.nodes.iter().find(|n| n.kind == NodeKind::Method && n.name == "greet").unwrap();
    assert_eq!(method.qualified_name, "Widget::greet");
    assert!(result.edges.iter().any(|e| e.kind == EdgeKind::Contains && e.source == classes[0].id && e.target == method.id));
}

#[test]
fn zit_property_names_come_from_declarators() {
    let source = "@interface Tests : NSObject\n@property (nonatomic) int runs;\n@property (nonatomic, copy) NSString *title;\n@end\n";
    let result = extract_tree_sitter("Tests.h", source, &ObjcExtractor::default());
    for (name, line) in [("runs", 2), ("title", 3)] {
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Property && n.name == name && n.start_line == line), "missing property {name}");
    }
}

#[test]
fn zit_import_names_exclude_delimiters() {
    let source = "#import <Foundation/Foundation.h>\n#import \"Foo.h\"\n";
    let result = extract_tree_sitter("Imports.m", source, &ObjcExtractor::default());
    for (name, line) in [("Foundation/Foundation.h", 1), ("Foo.h", 2)] {
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Import && n.name == name && n.start_line == line), "missing import {name}: {:?}", result.nodes);
    }
}

#[test]
fn zit_return_types_skip_qualifiers_and_non_class_types() {
    let source = "@implementation Factory\n+ (Bar *)create { return 0; }\n+ (nullable Bar *)maybe { return 0; }\n+ (__strong Bar *)owned { return 0; }\n- (void)run {}\n- (id)object { return 0; }\n+ (instancetype)shared { return 0; }\n@end\n";
    let result = extract_tree_sitter("Factory.m", source, &ObjcExtractor::default());
    for (name, expected) in [("create", Some("Bar")), ("maybe", Some("Bar")), ("owned", Some("Bar")), ("run", None), ("object", None), ("shared", None)] {
        let node = result.nodes.iter().find(|n| n.kind == NodeKind::Method && n.name == name).unwrap();
        assert_eq!(node.return_type.as_deref(), expected, "{name}");
    }
}

#[test]
fn zit_typedefs_with_bodies_emit_the_underlying_kind() {
    let source = "typedef enum Color { Red, Blue } Color;\ntypedef struct Point { int x; } Point;\ntypedef union Value { int x; float y; } Value;\n";
    let result = extract_tree_sitter("Types.h", source, &ObjcExtractor::default());
    for (kind, name, line) in [(NodeKind::Enum, "Color", 1), (NodeKind::Struct, "Point", 2), (NodeKind::Union, "Value", 3)] {
        assert!(result.nodes.iter().any(|n| n.kind == kind && n.name == name && n.start_line == line), "missing {kind:?} {name}: {:?}", result.nodes);
    }
}

#[test]
fn zit_message_calls_preserve_all_selector_keywords() {
    let source = "@implementation Widget\n- (void)run {\n  [obj a:1 b:2];\n  [c reset];\n  [c storeImage:k];\n}\n@end\n";
    let result = extract_tree_sitter("Widget.m", source, &ObjcExtractor::default());
    for (name, line) in [("obj.a:b:", 3), ("c.reset", 4), ("c.storeImage:", 5)] {
        assert!(result.unresolved_references.iter().any(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.reference_name == name && r.line == line), "missing call {name}: {:?}", result.unresolved_references);
    }
}
