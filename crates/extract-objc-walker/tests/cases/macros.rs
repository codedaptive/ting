use crate::*;

#[test]
fn lone_macros_no_longer_swallow_the_header() {
    let source = "#import <Foundation/Foundation.h>\n\nNS_ASSUME_NONNULL_BEGIN\n\ntypedef struct {\n    int width;\n} SDImageSize;\n\nOF_SUBCLASSING_RESTRICTED\n@interface SDImageCache : NSObject <NSCacheDelegate>\n{\n    int _count;\n}\n@property (nonatomic) int limit;\n- (void)clear;\n@end\n\nNS_ASSUME_NONNULL_END\n";
    for source in [source.to_string(), source.replace('\n', "\r\n")] {
        let result = extract_tree_sitter("src/SDImageCache.h", &source, &ObjcExtractor);
        for (kind, qualified) in [
            (NodeKind::Struct, "SDImageSize"),
            (NodeKind::Class, "SDImageCache"),
            (NodeKind::Property, "SDImageCache::limit"),
        ] {
            assert!(
                result.nodes.iter().any(|n| n.kind == kind && n.qualified_name == qualified),
                "missing {qualified}: {:?}",
                result.nodes
            );
        }
        for (kind, name) in [(EdgeKind::Extends, "NSObject"), (EdgeKind::Implements, "NSCacheDelegate")] {
            assert!(
                result
                    .unresolved_references
                    .iter()
                    .any(|r| r.reference_kind == ReferenceKind::Edge(kind) && r.reference_name == name),
                "missing {kind:?} {name}: {:?}",
                result.unresolved_references
            );
        }
    }
}

#[test]
fn lone_macros_are_blanked_in_place_except_in_method_bodies() {
    let source = "#import <Foundation/Foundation.h>\nNS_ASSUME_NONNULL_BEGIN\n@implementation SDImageCache\n- (void)clear\n{\n\tOF_UNRECOGNIZED_SELECTOR\n}\nOF_SINGLETON_METHODS\n@end\nNS_ASSUME_NONNULL_END\n";
    for source in [source.to_string(), source.replace('\n', "\r\n")] {
        let blanked = ObjcExtractor.pre_parse(&source, "Cache.m");
        assert_eq!(blanked.len(), source.len());
        for name in ["NS_ASSUME_NONNULL_BEGIN", "NS_ASSUME_NONNULL_END", "OF_SINGLETON_METHODS"] {
            assert!(!blanked.contains(name), "macro not blanked: {name}");
        }
        assert!(blanked.contains("\tOF_UNRECOGNIZED_SELECTOR"));
        assert_eq!(blanked.lines().count(), source.lines().count());
    }
}

#[test]
fn foundation_enum_macro_is_rewritten_before_extraction() {
    let source = "typedef NS_ENUM(NSInteger, Mode) {\n    ModeA,\n    ModeB\n};\n";
    let result = extract_tree_sitter("src/Mode.h", source, &ObjcExtractor);
    for (kind, qualified) in
        [(NodeKind::Enum, "Mode"), (NodeKind::EnumMember, "Mode::ModeA"), (NodeKind::EnumMember, "Mode::ModeB")]
    {
        assert!(
            result.nodes.iter().any(|n| n.kind == kind && n.qualified_name == qualified),
            "missing {qualified}: {:?}",
            result.nodes
        );
    }
}

#[test]
fn attribute_macro_class_and_implementation_are_extracted() {
    let header = "#import <Foundation/Foundation.h>\n#import \"KSInstallation.h\"\n\nNS_ASSUME_NONNULL_BEGIN\n\nNS_SWIFT_NAME(StandardInstallation)\n@interface KSStandardInstallation : KSInstallation\n@end\n\nNS_ASSUME_NONNULL_END\n";
    let implementation = "#import \"KSStandardInstallation.h\"\n\n@implementation KSStandardInstallation\n- (BOOL)validate\n{\n\treturn [super validate];\n}\n@end\n";
    for (path, source) in [("src/KSStandardInstallation.h", header), ("src/KSStandardInstallation.m", implementation)] {
        let result = extract_tree_sitter(path, source, &ObjcExtractor);
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.kind == NodeKind::Class && n.name == "KSStandardInstallation" && n.file_path == path),
            "{:?}",
            result.nodes
        );
        if path.ends_with(".m") {
            assert!(result
                .nodes
                .iter()
                .any(|n| n.kind == NodeKind::Method && n.qualified_name == "KSStandardInstallation::validate"));
        }
    }
}
