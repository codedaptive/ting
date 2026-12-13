//! The six ported ObjC cases, adapted from d1648519.
//! Existing SynthIndex runs actual extraction, writes StoreBatch, then resolve_store_references.

use crate::support::synth_index::SynthIndex;
use ::shared_model::{EdgeKind, NodeKind, ReferenceKind};

const TYPES: &str = "@interface NSObject\n@end\n@interface NSString : NSObject\n@end\n@protocol Delegate\n@end\ntypedef struct pause_event { int paused; } pause_event;\nstruct client { int fd; };\nenum Color { Red, Green };\ntypedef union { int i; } value;\ntypedef long MyInt;\n";

const COLLECTIONS_H: &str = "@interface OFDictionary : OFObject\n- (id)mutableCopy;\n- (id)objectForKey: (id)key;\n@end\n@interface OFArray : OFObject\n- (id)mutableCopy;\n@end\n@interface RCTComposedViewRegistry : OFDictionary\n- (id)objectForKey: (id)key;\n@end\n";
const COLLECTIONS_M: &str = "#import \"Collections.h\"\n@implementation OFDictionary\n- (id)mutableCopy { return self; }\n- (id)objectForKey: (id)key { return nil; }\n@end\n@implementation OFArray\n- (id)mutableCopy { return self; }\n@end\n@implementation RCTComposedViewRegistry\n- (id)objectForKey: (id)key { return nil; }\n@end\n";

fn called_names(index: &SynthIndex, file: &str, name: &str) -> Vec<String> {
    let caller = &index.nodes_named(name, file)[0];
    let mut names: Vec<String> = index
        .calls_out(&caller.id)
        .iter()
        .map(|edge| {
            index
                .store()
                .node_by_id(&edge.target)
                .unwrap()
                .unwrap()
                .qualified_name
        })
        .collect();
    names.sort();
    names
}

pub(crate) const CASES: &[crate::Case] = &[
    // objc-member-type-refs.test.ts:66-99: members by value/pointer/tag/callback, and an alias's target.
    ("rit_objc_indexed_member_types_and_alias_reach_their_declarations", || {
        let index = SynthIndex::new(&[
            ("Types.h", TYPES),
            ("Server.h", "#import \"Types.h\"\nstruct server {\n    pause_event pauses[3];\n    struct client *current;\n    enum Color color;\n    value in_union;\n    MyInt count;\n    NSString *name;\n    pause_event (*callback)(MyInt);\n    int port;\n    char *text;\n};\ntypedef struct server Server;\n@interface Controller : NSObject\n@end\n"),
        ], false);
        let server = index.node("server", NodeKind::Struct);
        let mut targets: Vec<String> = index
            .store()
            .edges_out(&server.id, &[EdgeKind::References])
            .unwrap()
            .iter()
            .map(|e| {
                let n = index.store().node_by_id(&e.target).unwrap().unwrap();
                format!("{} {} @{}", n.kind, n.name, n.file_path)
            })
            .collect();
        targets.sort();
        assert_eq!(
            targets,
            [
                "class NSString @Types.h",
                "enum Color @Types.h",
                "struct client @Types.h",
                "struct pause_event @Types.h",
                "struct pause_event @Types.h",
                "type_alias MyInt @Types.h",
                "type_alias MyInt @Types.h",
                "union value @Types.h"
            ]
        );
        let alias = index.node("Server", NodeKind::TypeAlias);
        let edges = index
            .store()
            .edges_out(&alias.id, &[EdgeKind::References])
            .unwrap();
        assert_eq!(
            index.pairs(&edges),
            [("Server.h:13".into(), "Server.h:2".into())]
        );
    }),
    // objc-member-type-refs.test.ts:123-142: only mine/local. Neither outcome for the NSString half is asserted.
    ("rit_objc_indexed_member_type_defined_in_a_source_file_stays_in_that_file", || {
        let index = SynthIndex::new(&[
            ("Types.h", TYPES),
            ("One.m", "#import \"Types.h\"\nstruct local { int a; };\nstruct mine { struct local *l; };\n@implementation NSString\n@end\n"),
            ("Two.m", "#import \"Types.h\"\nstruct other { struct local *l; NSString *s; };\n"),
        ], false);
        let mine = index.node("mine", NodeKind::Struct);
        let other = index.node("other", NodeKind::Struct);
        let mine_edges = index
            .store()
            .edges_out(&mine.id, &[EdgeKind::References])
            .unwrap();
        assert_eq!(
            index.pairs(&mine_edges),
            [("One.m:3".into(), "One.m:2".into())]
        );
        let other_edges = index
            .store()
            .edges_out(&other.id, &[EdgeKind::References])
            .unwrap();
        let local_targets: Vec<String> = other_edges
            .iter()
            .filter_map(|edge| {
                let node = index.store().node_by_id(&edge.target).unwrap().unwrap();
                (node.name == "local").then_some(node.file_path)
            })
            .collect();
        assert!(local_targets.is_empty(), "{local_targets:?}");
        let unresolved = index
            .store()
            .references_from_nodes(&[&other.id], &[ReferenceKind::Edge(EdgeKind::References)])
            .unwrap();
        assert!(
            unresolved.iter().any(|r| r.reference_name == "local"),
            "the extracted cross-file local reference must exist: {unresolved:?}"
        );
    }),
    // objc-super-send.test.ts:79-83: extraction supplies the actual super-send references.
    ("rit_objc_indexed_super_send_reaches_only_the_superclass", || {
        let index = SynthIndex::new(&[
            ("Base.h", "#import <Foundation/Foundation.h>\n@interface Base : NSObject\n- (instancetype)init;\n@end\n"),
            ("Base.m", "#import \"Base.h\"\n@implementation Base\n- (instancetype)init {\n    self = [super init];\n    return self;\n}\n@end\n"),
            ("Child.h", "#import \"Base.h\"\n@interface Child : Base\n@end\n"),
            ("Child.m", "#import \"Child.h\"\n@implementation Child\n- (instancetype)init {\n    self = [super init];\n    return self;\n}\n@end\n"),
            ("Other.m", "#import <Foundation/Foundation.h>\n@interface Other : NSObject\n@end\n@implementation Other\n- (instancetype)init {\n    self = [super init];\n    return self;\n}\n@end\n"),
        ], false);
        let child = &index.nodes_named("init", "Child.m")[0];
        let base = &index.nodes_named("init", "Base.m")[0];
        let other = &index.nodes_named("init", "Other.m")[0];
        let targets: Vec<String> = index
            .calls_out(&child.id)
            .iter()
            .map(|e| {
                index
                    .store()
                    .node_by_id(&e.target)
                    .unwrap()
                    .unwrap()
                    .qualified_name
            })
            .collect();
        assert_eq!(targets, ["Base::init"]);
        assert!(index.calls_out(&base.id).is_empty());
        assert!(index.calls_out(&other.id).is_empty());
    }),
    // objc-typed-receivers.test.ts:158-177: the negative guard includes a real extracted call and project namesakes.
    ("rit_objc_indexed_external_member_receiver_does_not_reach_a_project_method", || {
        let index = SynthIndex::new(&[
            ("React/Collections.h", COLLECTIONS_H),
            ("React/Collections.m", COLLECTIONS_M),
            ("React/RCTSurfaceRegistry.m", "#import \"Collections.h\"\n@implementation RCTSurfaceRegistry {\n  NSMapTable<id, id> *_registry;\n}\n- (id)surfaceForRootTag:(id)rootTag\n{\n  return [_registry objectForKey:rootTag];\n}\n@end\n"),
        ], false);
        let caller = &index.nodes_named("surfaceForRootTag:", "React/RCTSurfaceRegistry.m")[0];
        let pending = index
            .store()
            .references_from_nodes(&[&caller.id], &[ReferenceKind::Edge(EdgeKind::Calls)])
            .unwrap();
        assert!(
            pending
                .iter()
                .any(|r| r.line == 7 && r.reference_name.ends_with("objectForKey:")),
            "the negative must exercise the extracted call: {pending:?}"
        );
        assert!(!index
            .nodes_named("objectForKey:", "React/Collections.m")
            .is_empty());
        assert!(index.calls_out(&caller.id).is_empty());
    }),
    // objc-lone-macro-lines.test.ts:113-169: real extraction must feed the superclass lookup.
    ("rit_objc_indexed_macro_prefixed_class_sends_super_to_its_superclass", || {
        let index = SynthIndex::new(&[
            ("src/KSInstallation.h", "#import <Foundation/Foundation.h>\n\nNS_ASSUME_NONNULL_BEGIN\n\n@interface KSInstallation : NSObject\n- (BOOL)validate;\n@end\n\nNS_ASSUME_NONNULL_END\n"),
            ("src/KSInstallation.m", "#import \"KSInstallation.h\"\n\n@implementation KSInstallation\n- (BOOL)validate\n{\n\treturn YES;\n}\n@end\n"),
            ("src/KSStandardInstallation.h", "#import <Foundation/Foundation.h>\n#import \"KSInstallation.h\"\n\nNS_ASSUME_NONNULL_BEGIN\n\nNS_SWIFT_NAME(StandardInstallation)\n@interface KSStandardInstallation : KSInstallation\n@end\n\nNS_ASSUME_NONNULL_END\n"),
            ("src/KSStandardInstallation.m", "#import \"KSStandardInstallation.h\"\n\n@implementation KSStandardInstallation\n- (BOOL)validate\n{\n\treturn [super validate];\n}\n@end\n"),
        ], false);
        assert_eq!(
            called_names(&index, "src/KSStandardInstallation.m", "validate"),
            ["KSInstallation::validate"]
        );
    }),
    // objc-same-name-protocol.test.ts:52-55: extraction supplies the implements reference and both header copies.
    ("rit_objc_indexed_class_implements_namesake_protocol_in_its_own_header", || {
        let header = "#import <Foundation/Foundation.h>\n\n@protocol SDDiskCache <NSObject>\n- (nullable NSData *)dataForKey:(nonnull NSString *)key;\n@end\n\n@interface SDDiskCache : NSObject <SDDiskCache>\n@end\n";
        let index = SynthIndex::new(&[
            ("SDWebImage/Core/SDDiskCache.h", header),
            ("SDWebImage/include/SDWebImage/SDDiskCache.h", header),
            ("Examples/SwiftUIDemo/ContentView.swift", "import SwiftUI\n\nstruct ContentView: View {\n    var body: some View { Text(\"x\") }\n}\n"),
        ], false);
        let class = index
            .nodes_named("SDDiskCache", "SDWebImage/Core/SDDiskCache.h")
            .into_iter()
            .find(|n| n.kind == NodeKind::Class)
            .unwrap();
        let edges = index
            .store()
            .edges_out(&class.id, &[EdgeKind::Implements])
            .unwrap();
        let targets: Vec<String> = edges
            .iter()
            .map(|e| {
                let n = index.store().node_by_id(&e.target).unwrap().unwrap();
                format!("{} {}", n.kind, n.file_path)
            })
            .collect();
        assert_eq!(targets, ["protocol SDWebImage/Core/SDDiskCache.h"]);
    }),
];
