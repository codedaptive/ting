// codechi:test rit
use extract_base::tree_sitter::extract_tree_sitter;
use extract_objc::objc::ObjcExtractor;
use shared::NodeKind;

#[test]
fn zit_protocol_and_class_with_the_same_name_are_distinct() {
    let source = "@protocol SDDiskCache <NSObject>\n@end\n@interface SDDiskCache : NSObject <SDDiskCache>\n@end\n";
    let result = extract_tree_sitter("SDWebImage/Core/SDDiskCache.h", source, &ObjcExtractor::default());
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Protocol && n.name == "SDDiskCache" && n.start_line == 1 && n.end_line == 2));
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Class && n.name == "SDDiskCache" && n.start_line == 3 && n.end_line == 4));
}
