//! Fork 4fdda779's typed-receiver outcomes through real ObjC extraction, resolution and Store.
//! SynthIndex uses extract_language_source and public resolve_store_references, not handmade nodes.

use crate::support::synth_index::SynthIndex;
use ::shared_model::{EdgeKind, Node, NodeKind, ReferenceKind};

const COLLECTIONS_H: &str = "@interface OFDictionary : OFObject\n- (id)mutableCopy;\n- (id)objectForKey: (id)key;\n@end\n@interface OFArray : OFObject\n- (id)mutableCopy;\n@end\n@interface RCTComposedViewRegistry : OFDictionary\n- (id)objectForKey: (id)key;\n@end\n";
const COLLECTIONS_M: &str = "#import \"Collections.h\"\n@implementation OFDictionary\n- (id)mutableCopy { return self; }\n- (id)objectForKey: (id)key { return nil; }\n@end\n@implementation OFArray\n- (id)mutableCopy { return self; }\n@end\n@implementation RCTComposedViewRegistry\n- (id)objectForKey: (id)key { return nil; }\n@end\n";

fn extracted(index: &SynthIndex, file: &str, name: &str, kind: NodeKind) -> Node {
    let mut nodes: Vec<_> = index
        .nodes_named(name, file)
        .into_iter()
        .filter(|node| node.kind == kind)
        .collect();
    assert_eq!(
        nodes.len(),
        1,
        "one extracted {kind} {name} in {file}: {nodes:?}"
    );
    nodes.pop().unwrap()
}

fn called_names(index: &SynthIndex, file: &str, method: &str) -> Vec<String> {
    let caller = extracted(index, file, method, NodeKind::Method);
    let mut names: Vec<_> = index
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
    // objc-typed-receivers.test.ts:81-155, both fork EOL variants in one outcome.
    ("rit_objc_typed_extraction_store_resolves_inherited_and_synthesized_members", || {
        const RESPONSE_H: &str = "#import \"Collections.h\"\n@interface OFHTTPResponse : OFObject\n    <OFCopying>\n{\n\tOFDictionary *_headers;\n}\n@property (nonatomic, copy) OFArray *cookies;\n@end\n";
        const SERVER_H: &str = "#import \"OFHTTPResponse.h\"\n@interface OFHTTPServerResponse : OFHTTPResponse <OFReadyForReadingObserving,\n    OFReadyForWritingObserving>\n/**\n * @brief The trailer fields.\n */\n@property OF_NULLABLE_PROPERTY (copy, nonatomic)\n    OFArray *trailerFields;\n@end\n";
        const SERVER_M: &str = "#import \"OFHTTPServerResponse.h\"\n@interface OFHTTPServerResponse ()\n@property (nonatomic) OFArray *pending;\n@end\n\n@implementation OFHTTPServerResponse\n{\n\tOFArray *_trailers, *_parts;\n\tOFDictionary *mFields;\n}\n@synthesize pending = mPending;\n\n- (id)inherited\n{\n\treturn [_headers mutableCopy];\n}\n\n- (id)fromBlock\n{\n\t[_parts mutableCopy];\n\treturn [mFields objectForKey: @\"Server\"];\n}\n\n- (id)synthesizedByName\n{\n\treturn [mPending mutableCopy];\n}\n\n- (id)synthesized\n{\n\treturn [_trailerFields mutableCopy];\n}\n\n- (id)throughSelf\n{\n\treturn [self.cookies mutableCopy];\n}\n@end\n";
        for crlf in [false, true] {
            let files: Vec<_> = [
                ("src/Collections.h", COLLECTIONS_H),
                ("src/Collections.m", COLLECTIONS_M),
                ("src/OFHTTPResponse.h", RESPONSE_H),
                ("src/OFHTTPServerResponse.h", SERVER_H),
                ("src/OFHTTPServerResponse.m", SERVER_M),
            ]
            .into_iter()
            .map(|(path, source)| {
                (
                    path,
                    if crlf {
                        source.replace('\n', "\r\n")
                    } else {
                        source.into()
                    },
                )
            })
            .collect();
            let borrowed: Vec<_> = files
                .iter()
                .map(|(path, source)| (*path, source.as_str()))
                .collect();
            let index = SynthIndex::new(&borrowed, false);
            extracted(
                &index,
                "src/OFHTTPResponse.h",
                "cookies",
                NodeKind::Property,
            );
            extracted(
                &index,
                "src/OFHTTPServerResponse.h",
                "trailerFields",
                NodeKind::Property,
            );
            extracted(
                &index,
                "src/OFHTTPServerResponse.m",
                "pending",
                NodeKind::Property,
            );
            let file = "src/OFHTTPServerResponse.m";
            assert_eq!(
                called_names(&index, file, "inherited"),
                ["OFDictionary::mutableCopy"],
                "CRLF={crlf}"
            );
            assert_eq!(
                called_names(&index, file, "fromBlock"),
                ["OFArray::mutableCopy", "OFDictionary::objectForKey:"],
                "CRLF={crlf}"
            );
            assert_eq!(
                called_names(&index, file, "synthesizedByName"),
                ["OFArray::mutableCopy"],
                "CRLF={crlf}"
            );
            assert_eq!(
                called_names(&index, file, "synthesized"),
                ["OFArray::mutableCopy"],
                "CRLF={crlf}"
            );
            assert_eq!(
                called_names(&index, file, "throughSelf"),
                ["OFArray::mutableCopy"],
                "CRLF={crlf}"
            );
        }
    }),
    // objc-typed-receivers.test.ts:179-207: the bare name is not self.arcs or _arcs.
    ("rit_objc_typed_extraction_store_uses_parameter_not_bare_property", || {
        let file = "src/OFASN1ObjectIdentifier.m";
        let index = SynthIndex::new(&[
            ("src/Collections.h", COLLECTIONS_H),
            ("src/Collections.m", COLLECTIONS_M),
            (file, "#import \"Collections.h\"\n@interface OFASN1ObjectIdentifier : OFObject\n@property (readonly, nonatomic) OFDictionary *arcs;\n@end\n\n@implementation OFASN1ObjectIdentifier\n- (instancetype)initWithArcs: (OFArray OF_GENERIC(OFNumber *) *)arcs\n{\n\t[arcs mutableCopy];\n\treturn self;\n}\n\n- (instancetype)initWithAnyArcs: (id)arcs\n{\n\t[arcs mutableCopy];\n\treturn self;\n}\n@end\n"),
        ], false);
        extracted(&index, file, "arcs", NodeKind::Property);
        assert_eq!(
            called_names(&index, file, "initWithArcs:"),
            ["OFArray::mutableCopy"]
        );
        let untyped = extracted(&index, file, "initWithAnyArcs:", NodeKind::Method);
        let references = index
            .store()
            .references_from_nodes(&[&untyped.id], &[ReferenceKind::Edge(EdgeKind::Calls)])
            .unwrap();
        assert!(references.iter().any(|reference| reference.line == 15 && reference.reference_name == "arcs.mutableCopy"), "the real untyped call must exist: {references:?}");
        assert!(!called_names(&index, file, "initWithAnyArcs:")
            .iter()
            .any(|name| name == "OFDictionary::mutableCopy"));
    }),
    // objc-typed-receivers.test.ts:210-251: the same class/property names in another app must not type this call.
    ("rit_objc_typed_extraction_store_uses_property_from_the_calling_app", || {
        let caller = "Examples/Demo B/ViewController.m";
        let index = SynthIndex::new(&[
            ("Shared/Gadgets.h", "@interface Widget : OFObject\n- (void)refresh;\n@end\n@interface Gadget : OFObject\n- (void)refresh;\n@end\n"),
            ("Shared/Gadgets.m", "#import \"Gadgets.h\"\n@implementation Widget\n- (void)refresh { }\n@end\n@implementation Gadget\n- (void)refresh { }\n@end\n"),
            ("Examples/Demo A/ViewController.h", "#import \"Gadgets.h\"\n@interface ViewController : OFObject\n@property (weak, nonatomic) IBOutlet Widget *imageView1;\n@end\n"),
            ("Examples/Demo B/ViewController.h", "#import \"Gadgets.h\"\n@interface ViewController : OFObject\n@property (weak, nonatomic) IBOutlet Gadget *imageView1;\n@end\n"),
            (caller, "#import \"ViewController.h\"\n@implementation ViewController\n- (void)viewDidLoad\n{\n\t[self.imageView1 refresh];\n}\n@end\n"),
        ], false);
        for file in [
            "Examples/Demo A/ViewController.h",
            "Examples/Demo B/ViewController.h",
        ] {
            extracted(&index, file, "imageView1", NodeKind::Property);
        }
        assert_eq!(
            called_names(&index, caller, "viewDidLoad"),
            ["Gadget::refresh"]
        );
    }),
    // objc-message-scope.test.ts:25-93,109-117: typed local/hierarchy calls, not proxy overrides or a C-call property.
    ("rit_objc_typed_extraction_store_preserves_message_scope", || {
        let index = SynthIndex::new(&[
            ("Core/SDWeakProxy.h", "#import <Foundation/Foundation.h>\n@interface SDWeakProxy : NSProxy\n- (Class)class;\n- (BOOL)respondsToSelector:(SEL)aSelector;\n@end\n"),
            ("Core/SDWeakProxy.m", "#import \"SDWeakProxy.h\"\n@implementation SDWeakProxy\n- (Class)class {\n    return nil;\n}\n- (BOOL)respondsToSelector:(SEL)aSelector {\n    return NO;\n}\n@end\n"),
            ("Core/SDPrefetchToken.h", "#import <Foundation/Foundation.h>\n@interface SDPrefetchToken : NSObject\n@property (nonatomic, copy) void (^completionBlock)(void);\n@end\n"),
            ("Core/FMResultSet.h", "#import <Foundation/Foundation.h>\n@interface FMResultSet : NSObject\n- (BOOL)next;\n@end\n"),
            ("Core/FMResultSet.m", "#import \"FMResultSet.h\"\n@implementation FMResultSet\n- (BOOL)next {\n    return NO;\n}\n@end\n"),
            ("Core/SDBase.h", "#import <Foundation/Foundation.h>\n@interface SDBase : NSObject\n- (void)prepare;\n@end\n"),
            ("Core/SDBase.m", "#import \"SDBase.h\"\n@implementation SDBase\n- (void)prepare {\n}\n@end\n"),
            ("Core/SDCache.h", "#import \"SDBase.h\"\n@interface SDCache : SDBase\n- (void)storeWithCompletion:(void (^)(void))completionBlock image:(id)image;\n@end\n"),
            ("Core/SDCache.m", "#import \"SDCache.h\"\n#import \"FMResultSet.h\"\n@implementation SDCache\n- (void)storeWithCompletion:(void (^)(void))completionBlock image:(id)image {\n    Class cls = [self class];\n    [super prepare];\n    [self helper];\n    FMResultSet *rs = [self query];\n    while ([rs next]) {\n    }\n    if ([image respondsToSelector:@selector(copy)]) {\n    }\n    completionBlock();\n}\n- (void)helper {\n}\n- (FMResultSet *)query {\n    return nil;\n}\n@end\n"),
        ], false);
        assert_eq!(
            called_names(&index, "Core/SDCache.m", "storeWithCompletion:image:"),
            [
                "FMResultSet::next",
                "SDBase::prepare",
                "SDCache::helper",
                "SDCache::query"
            ]
        );
    }),
];
