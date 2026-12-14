//! Objective-C typed message receivers, with the fork extractor's nodes supplied by hand.

pub(crate) mod integration {
use ::resolve_driver::ReferenceResolver;
    use resolve_context_memory::MemoryContext;
    use resolve_base_model::context::ResolutionContext;
    use ::resolve_base_model::types::UnresolvedRef;
    use ::shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

    fn node(kind: NodeKind, qualified: &str, file: &str, start: u32, end: u32) -> Node {
        Node {
            id: format!("{}:{file}:{qualified}:{start}", kind.as_str()),
            kind, name: qualified.rsplit("::").next().unwrap_or(qualified).into(),
            qualified_name: qualified.into(), file_path: file.into(), language: Language::Objc,
            start_line: start, end_line: end, start_column: 0, end_column: 0,
            docstring: None, signature: None, visibility: None, is_exported: None,
            is_async: None, is_static: None, is_abstract: None, decorators: None,
            type_parameters: None, return_type: None, updated_at: 0,
        }
    }

    fn project(files: &[(&str, &str)], nodes: Vec<Node>) -> MemoryContext {
        let mut ctx = MemoryContext::default();
        for (path, source) in files { ctx.add_file(path, source); }
        for n in nodes { ctx.add_node(n); }
        ctx
    }

    fn targets(ctx: &MemoryContext, from: &Node, calls: &[(&str, u32)]) -> Vec<String> {
        let resolver = ReferenceResolver::new(ctx);
        let mut result: Vec<_> = calls.iter().filter_map(|(name, line)| {
            let r = UnresolvedRef {
                from_node_id: from.id.clone(), reference_name: (*name).into(),
                reference_kind: ReferenceKind::Edge(EdgeKind::Calls), line: *line, column: 4,
                file_path: from.file_path.clone(), language: Language::Objc,
                candidates: None, row_id: None, name_tail: None,
            };
            resolver.resolve_one(&r).and_then(|found| ctx.get_node_by_id(&found.target_node_id))
                .map(|n| n.qualified_name)
        }).collect();
        result.sort();
        result
    }

    const COLLECTIONS_H: &str = "@interface OFDictionary : OFObject\n- (id)mutableCopy;\n- (id)objectForKey: (id)key;\n@end\n@interface OFArray : OFObject\n- (id)mutableCopy;\n@end\n@interface RCTComposedViewRegistry : OFDictionary\n- (id)objectForKey: (id)key;\n@end\n";
    const COLLECTIONS_M: &str = "#import \"Collections.h\"\n@implementation OFDictionary\n- (id)mutableCopy { return self; }\n- (id)objectForKey: (id)key { return nil; }\n@end\n@implementation OFArray\n- (id)mutableCopy { return self; }\n@end\n@implementation RCTComposedViewRegistry\n- (id)objectForKey: (id)key { return nil; }\n@end\n";

    fn collections(dir: &str) -> Vec<Node> {
        let h = format!("{dir}/Collections.h");
        let m = format!("{dir}/Collections.m");
        vec![
            node(NodeKind::Class, "OFDictionary", &h, 1, 4),
            node(NodeKind::Method, "OFDictionary::mutableCopy", &h, 2, 2),
            node(NodeKind::Method, "OFDictionary::objectForKey:", &h, 3, 3),
            node(NodeKind::Class, "OFArray", &h, 5, 7),
            node(NodeKind::Method, "OFArray::mutableCopy", &h, 6, 6),
            node(NodeKind::Class, "RCTComposedViewRegistry", &h, 8, 10),
            node(NodeKind::Method, "RCTComposedViewRegistry::objectForKey:", &h, 9, 9),
            node(NodeKind::Class, "OFDictionary", &m, 2, 5),
            node(NodeKind::Method, "OFDictionary::mutableCopy", &m, 3, 3),
            node(NodeKind::Method, "OFDictionary::objectForKey:", &m, 4, 4),
            node(NodeKind::Class, "OFArray", &m, 6, 8),
            node(NodeKind::Method, "OFArray::mutableCopy", &m, 7, 7),
            node(NodeKind::Class, "RCTComposedViewRegistry", &m, 9, 11),
            node(NodeKind::Method, "RCTComposedViewRegistry::objectForKey:", &m, 10, 10),
        ]
    }

    const RESPONSE_H: &str = "#import \"Collections.h\"\n@interface OFHTTPResponse : OFObject\n    <OFCopying>\n{\n\tOFDictionary *_headers;\n}\n@property (nonatomic, copy) OFArray *cookies;\n@end\n";
    const SERVER_H: &str = "#import \"OFHTTPResponse.h\"\n@interface OFHTTPServerResponse : OFHTTPResponse <OFReadyForReadingObserving,\n    OFReadyForWritingObserving>\n/**\n * @brief The trailer fields.\n */\n@property OF_NULLABLE_PROPERTY (copy, nonatomic)\n    OFArray *trailerFields;\n@end\n";
    const SERVER_M: &str = "#import \"OFHTTPServerResponse.h\"\n@interface OFHTTPServerResponse ()\n@property (nonatomic) OFArray *pending;\n@end\n\n@implementation OFHTTPServerResponse\n{\n\tOFArray *_trailers, *_parts;\n\tOFDictionary *mFields;\n}\n@synthesize pending = mPending;\n\n- (id)inherited\n{\n\treturn [_headers mutableCopy];\n}\n\n- (id)fromBlock\n{\n\t[_parts mutableCopy];\n\treturn [mFields objectForKey: @\"Server\"];\n}\n\n- (id)synthesizedByName\n{\n\treturn [mPending mutableCopy];\n}\n\n- (id)synthesized\n{\n\treturn [_trailerFields mutableCopy];\n}\n\n- (id)throughSelf\n{\n\treturn [self.cookies mutableCopy];\n}\n@end\n";

    fn ivar_case(crlf: bool) {
        let eol = |s: &str| if crlf { s.replace('\n', "\r\n") } else { s.to_string() };
        let h = "src/OFHTTPResponse.h";
        let sh = "src/OFHTTPServerResponse.h";
        let sm = "src/OFHTTPServerResponse.m";
        let mut nodes = collections("src");
        nodes.extend([
            node(NodeKind::Class, "OFHTTPResponse", h, 2, 8),
            node(NodeKind::Property, "OFHTTPResponse::cookies", h, 7, 7),
            node(NodeKind::Class, "OFHTTPServerResponse", sh, 2, 9),
            node(NodeKind::Property, "OFHTTPServerResponse::trailerFields", sh, 7, 8),
            node(NodeKind::Class, "OFHTTPServerResponse", sm, 2, 4),
            node(NodeKind::Property, "OFHTTPServerResponse::pending", sm, 3, 3),
            node(NodeKind::Class, "OFHTTPServerResponse", sm, 6, 38),
        ]);
        let inherited = node(NodeKind::Method, "OFHTTPServerResponse::inherited", sm, 13, 16);
        let block = node(NodeKind::Method, "OFHTTPServerResponse::fromBlock", sm, 18, 22);
        let synth_name = node(NodeKind::Method, "OFHTTPServerResponse::synthesizedByName", sm, 24, 27);
        let synth = node(NodeKind::Method, "OFHTTPServerResponse::synthesized", sm, 29, 32);
        let through_self = node(NodeKind::Method, "OFHTTPServerResponse::throughSelf", sm, 34, 37);
        nodes.extend([inherited.clone(), block.clone(), synth_name.clone(), synth.clone(), through_self.clone()]);
        let ch = eol(COLLECTIONS_H); let cm = eol(COLLECTIONS_M); let rh = eol(RESPONSE_H);
        let server_h = eol(SERVER_H); let server_m = eol(SERVER_M);
        let ctx = project(&[("src/Collections.h", &ch), ("src/Collections.m", &cm), (h, &rh), (sh, &server_h), (sm, &server_m)], nodes);
        assert_eq!(targets(&ctx, &inherited, &[("_headers.mutableCopy", 15)]), ["OFDictionary::mutableCopy"]);
        assert_eq!(targets(&ctx, &block, &[("_parts.mutableCopy", 20), ("mFields.objectForKey:", 21)]), ["OFArray::mutableCopy", "OFDictionary::objectForKey:"]);
        assert_eq!(targets(&ctx, &synth_name, &[("mPending.mutableCopy", 26)]), ["OFArray::mutableCopy"]);
        assert_eq!(targets(&ctx, &synth, &[("_trailerFields.mutableCopy", 31)]), ["OFArray::mutableCopy"]);
        assert_eq!(targets(&ctx, &through_self, &[("self.cookies.mutableCopy", 36)]), ["OFArray::mutableCopy"]);
    }

    pub(crate) const CASES: &[crate::Case] = &[
        // fork __tests__/objc-typed-receivers.test.ts:77-81,150-154.
        ("zit_objc_class_ivars_and_properties_lf", || { ivar_case(false); }),
        // fork __tests__/objc-typed-receivers.test.ts:77-81,150-154.
        ("zit_objc_class_ivars_and_properties_crlf", || { ivar_case(true); }),
        // fork __tests__/objc-typed-receivers.test.ts:158-176.
        ("zit_objc_external_ivar_has_no_project_target", || {
            let file = "React/RCTSurfaceRegistry.m";
            let source = "#import \"Collections.h\"\n@implementation RCTSurfaceRegistry {\n  NSMapTable<id, id> *_registry;\n}\n- (id)surfaceForRootTag:(id)rootTag\n{\n  return [_registry objectForKey:rootTag];\n}\n@end\n";
            let method = node(NodeKind::Method, "RCTSurfaceRegistry::surfaceForRootTag:", file, 5, 8);
            let mut nodes = collections("React");
            nodes.extend([node(NodeKind::Class, "RCTSurfaceRegistry", file, 2, 9), method.clone()]);
            let ctx = project(&[("React/Collections.h", COLLECTIONS_H), ("React/Collections.m", COLLECTIONS_M), (file, source)], nodes);
            assert_eq!(targets(&ctx, &method, &[("_registry.objectForKey:", 7)]), Vec::<String>::new());
        }),
        // fork __tests__/objc-typed-receivers.test.ts:179-207.
        ("zit_objc_parameter_not_bare_property", || {
            let file = "src/OFASN1ObjectIdentifier.m";
            let source = "#import \"Collections.h\"\n@interface OFASN1ObjectIdentifier : OFObject\n@property (readonly, nonatomic) OFDictionary *arcs;\n@end\n\n@implementation OFASN1ObjectIdentifier\n- (instancetype)initWithArcs: (OFArray OF_GENERIC(OFNumber *) *)arcs\n{\n\t[arcs mutableCopy];\n\treturn self;\n}\n\n- (instancetype)initWithAnyArcs: (id)arcs\n{\n\t[arcs mutableCopy];\n\treturn self;\n}\n@end\n";
            let typed = node(NodeKind::Method, "OFASN1ObjectIdentifier::initWithArcs:", file, 7, 11);
            let any = node(NodeKind::Method, "OFASN1ObjectIdentifier::initWithAnyArcs:", file, 13, 17);
            let mut nodes = collections("src");
            nodes.extend([node(NodeKind::Class, "OFASN1ObjectIdentifier", file, 2, 4), node(NodeKind::Property, "OFASN1ObjectIdentifier::arcs", file, 3, 3), node(NodeKind::Class, "OFASN1ObjectIdentifier", file, 6, 18), typed.clone(), any.clone()]);
            let ctx = project(&[("src/Collections.h", COLLECTIONS_H), ("src/Collections.m", COLLECTIONS_M), (file, source)], nodes);
            assert_eq!(targets(&ctx, &typed, &[("arcs.mutableCopy", 9)]), ["OFArray::mutableCopy"]);
            // `(id)arcs` gives no type and a bare name is never a property's, so the call takes the untyped path: no edge,
            // neither the property's `OFDictionary` nor the sibling method's `OFArray` parameter.
            assert_eq!(targets(&ctx, &any, &[("arcs.mutableCopy", 15)]), Vec::<String>::new());
        }),
        // fork __tests__/objc-message-scope.test.ts:25-93,109-116.
        ("zit_objc_message_scope_includes_typed_local", || {
            let proxy_h = "#import <Foundation/Foundation.h>\n@interface SDWeakProxy : NSProxy\n- (Class)class;\n- (BOOL)respondsToSelector:(SEL)aSelector;\n@end\n";
            let proxy_m = "#import \"SDWeakProxy.h\"\n@implementation SDWeakProxy\n- (Class)class {\n    return nil;\n}\n- (BOOL)respondsToSelector:(SEL)aSelector {\n    return NO;\n}\n@end\n";
            let token_h = "#import <Foundation/Foundation.h>\n@interface SDPrefetchToken : NSObject\n@property (nonatomic, copy) void (^completionBlock)(void);\n@end\n";
            let fm_h = "#import <Foundation/Foundation.h>\n@interface FMResultSet : NSObject\n- (BOOL)next;\n@end\n";
            let fm_m = "#import \"FMResultSet.h\"\n@implementation FMResultSet\n- (BOOL)next {\n    return NO;\n}\n@end\n";
            let base_h = "#import <Foundation/Foundation.h>\n@interface SDBase : NSObject\n- (void)prepare;\n@end\n";
            let base_m = "#import \"SDBase.h\"\n@implementation SDBase\n- (void)prepare {\n}\n@end\n";
            let cache_h = "#import \"SDBase.h\"\n@interface SDCache : SDBase\n- (void)storeWithCompletion:(void (^)(void))completionBlock image:(id)image;\n@end\n";
            let cache_m = "#import \"SDCache.h\"\n#import \"FMResultSet.h\"\n@implementation SDCache\n- (void)storeWithCompletion:(void (^)(void))completionBlock image:(id)image {\n    Class cls = [self class];\n    [super prepare];\n    [self helper];\n    FMResultSet *rs = [self query];\n    while ([rs next]) {\n    }\n    if ([image respondsToSelector:@selector(copy)]) {\n    }\n    completionBlock();\n}\n- (void)helper {\n}\n- (FMResultSet *)query {\n    return nil;\n}\n@end\n";
            let p = "Core/SDWeakProxy.h"; let pm = "Core/SDWeakProxy.m"; let t = "Core/SDPrefetchToken.h";
            let fh = "Core/FMResultSet.h"; let fm = "Core/FMResultSet.m"; let bh = "Core/SDBase.h"; let bm = "Core/SDBase.m";
            let ch = "Core/SDCache.h"; let cm = "Core/SDCache.m";
            let method = node(NodeKind::Method, "SDCache::storeWithCompletion:image:", cm, 4, 14);
            let ctx = project(&[(p, proxy_h), (pm, proxy_m), (t, token_h), (fh, fm_h), (fm, fm_m), (bh, base_h), (bm, base_m), (ch, cache_h), (cm, cache_m)], vec![
                node(NodeKind::Class, "SDWeakProxy", p, 2, 5), node(NodeKind::Method, "SDWeakProxy::class", p, 3, 3), node(NodeKind::Method, "SDWeakProxy::respondsToSelector:", p, 4, 4),
                node(NodeKind::Class, "SDWeakProxy", pm, 2, 9), node(NodeKind::Method, "SDWeakProxy::class", pm, 3, 5), node(NodeKind::Method, "SDWeakProxy::respondsToSelector:", pm, 6, 8),
                node(NodeKind::Class, "SDPrefetchToken", t, 2, 4), node(NodeKind::Property, "SDPrefetchToken::completionBlock", t, 3, 3),
                node(NodeKind::Class, "FMResultSet", fh, 2, 4), node(NodeKind::Method, "FMResultSet::next", fh, 3, 3),
                node(NodeKind::Class, "FMResultSet", fm, 2, 6), node(NodeKind::Method, "FMResultSet::next", fm, 3, 5),
                node(NodeKind::Class, "SDBase", bh, 2, 4), node(NodeKind::Method, "SDBase::prepare", bh, 3, 3),
                node(NodeKind::Class, "SDBase", bm, 2, 5), node(NodeKind::Method, "SDBase::prepare", bm, 3, 4),
                node(NodeKind::Class, "SDCache", ch, 2, 4), node(NodeKind::Method, "SDCache::storeWithCompletion:image:", ch, 3, 3),
                node(NodeKind::Class, "SDCache", cm, 3, 20), method.clone(), node(NodeKind::Method, "SDCache::helper", cm, 15, 16), node(NodeKind::Method, "SDCache::query", cm, 17, 19),
            ]);
            assert_eq!(targets(&ctx, &method, &[("class", 5), ("prepare", 6), ("helper", 7), ("query", 8), ("rs.next", 9), ("image.respondsToSelector:", 11), ("completionBlock", 13)]), ["FMResultSet::next", "SDBase::prepare", "SDCache::helper", "SDCache::query"]);
        }),
        // fork __tests__/objc-typed-receivers.test.ts:210-251.
        ("zit_objc_same_name_class_in_separate_apps", || {
            let h = "Shared/Gadgets.h"; let m = "Shared/Gadgets.m";
            let ah = "Examples/Demo A/ViewController.h"; let bh = "Examples/Demo B/ViewController.h";
            let bm = "Examples/Demo B/ViewController.m";
            let gadgets_h = "@interface Widget : OFObject\n- (void)refresh;\n@end\n@interface Gadget : OFObject\n- (void)refresh;\n@end\n";
            let gadgets_m = "#import \"Gadgets.h\"\n@implementation Widget\n- (void)refresh { }\n@end\n@implementation Gadget\n- (void)refresh { }\n@end\n";
            let a = "#import \"Gadgets.h\"\n@interface ViewController : OFObject\n@property (weak, nonatomic) IBOutlet Widget *imageView1;\n@end\n";
            let b = "#import \"Gadgets.h\"\n@interface ViewController : OFObject\n@property (weak, nonatomic) IBOutlet Gadget *imageView1;\n@end\n";
            let source = "#import \"ViewController.h\"\n@implementation ViewController\n- (void)viewDidLoad\n{\n\t[self.imageView1 refresh];\n}\n@end\n";
            let method = node(NodeKind::Method, "ViewController::viewDidLoad", bm, 3, 6);
            let ctx = project(&[(h, gadgets_h), (m, gadgets_m), (ah, a), (bh, b), (bm, source)], vec![
                node(NodeKind::Class, "Widget", h, 1, 3), node(NodeKind::Method, "Widget::refresh", h, 2, 2),
                node(NodeKind::Class, "Gadget", h, 4, 6), node(NodeKind::Method, "Gadget::refresh", h, 5, 5),
                node(NodeKind::Class, "Widget", m, 2, 4), node(NodeKind::Method, "Widget::refresh", m, 3, 3),
                node(NodeKind::Class, "Gadget", m, 5, 7), node(NodeKind::Method, "Gadget::refresh", m, 6, 6),
                node(NodeKind::Class, "ViewController", ah, 2, 4), node(NodeKind::Property, "ViewController::imageView1", ah, 3, 3),
                node(NodeKind::Class, "ViewController", bh, 2, 4), node(NodeKind::Property, "ViewController::imageView1", bh, 3, 3),
                node(NodeKind::Class, "ViewController", bm, 2, 7), method.clone(),
            ]);
            assert_eq!(targets(&ctx, &method, &[("self.imageView1.refresh", 5)]), ["Gadget::refresh"]);
        }),
    ];
}
