//! Objective-C names resolved by their site (fork objc-super-send, objc-message-scope, objc-lone-macro-lines,
//! objc-file-scope-variables and objc-declaration-types tests, their indexed-project halves).
//!
//! Objective-C is not a kernel language, so each project here is the nodes and references the fork's extractor makes
//! for its files, written by hand (the indexed versions, over real Objective-C source and a store, are not tested
//! here): a class node per `@interface` and per `@implementation`, a method node `Class::selector` per declaration
//! and definition, and a `calls` reference named by the selector at the send.
//!
//! Typed receivers (objc-typed-receivers, and `[rs next]` in objc-message-scope) are in `objc_typed_receivers`.
//! Chained class-message sends `[[X alloc] init]`: fork :21029-21042, routed at :32891-32906.
//!
//! Not ported: every extraction half (objc-implementation-docs, objc-lone-macro-lines' blanking, the declaration-type
//! and file-scope-variable extraction cases): extraction's. objc-same-name-protocol (a class implementing its
//! namesake protocol in its own header): its indexed version, which indexes the real header, is not tested here.

use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_driver::ReferenceResolver;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

fn objc(kind: NodeKind, qualified: &str, file: &str, start: u32, end: u32) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    Node {
        id: format!("{}:{file}:{qualified}:{start}", kind.as_str()),
        kind,
        name: name.into(),
        qualified_name: qualified.into(),
        file_path: file.into(),
        language: Language::Objc,
        start_line: start,
        end_line: end,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

fn project(files: &[(&str, &str)], nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    for n in nodes {
        ctx.add_node(n);
    }
    ctx
}

/// The qualified name a `kind` reference named `name`, made from `from` at line `line` of its file, resolves to.
fn target(
    ctx: &MemoryContext,
    from: &Node,
    name: &str,
    kind: EdgeKind,
    line: u32,
) -> Option<String> {
    let id = target_id(ctx, from, name, kind, line)?;
    ctx.get_node_by_id(&id).map(|n| n.qualified_name)
}

/// The node id that reference resolves to.
fn target_id(
    ctx: &MemoryContext,
    from: &Node,
    name: &str,
    kind: EdgeKind,
    line: u32,
) -> Option<String> {
    let r = UnresolvedRef {
        from_node_id: from.id.clone(),
        reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(kind),
        line,
        column: 4,
        file_path: from.file_path.clone(),
        language: Language::Objc,
        candidates: None,
        row_id: None,
        name_tail: None,
    };
    ReferenceResolver::new(ctx)
        .resolve_one(&r)
        .map(|found| found.target_node_id)
}

fn call(ctx: &MemoryContext, from: &Node, name: &str, line: u32) -> Option<String> {
    target(ctx, from, name, EdgeKind::Calls, line)
}

macro_rules! objc_alloc_init_chain_cases {
    ($( $case:ident: ($name:literal, $line:literal, $binds:literal) ),+ $(,)?) => {
        pub(crate) const OBJC_ALLOC_INIT_CHAIN_CASES: &[crate::Case] = &[
            $((stringify!($case), || {
                let caller = objc(NodeKind::Method, "Caller::make", "Caller.m", 2, 5);
                let ctx = project(
                    &[
                        ("Widget.h", "@interface Widget : NSObject\n- (instancetype)init;\n@end\n"),
                        ("Gadget.h", "@interface Gadget : NSObject\n@end\n"),
                        ("Caller.m", "@implementation Caller\n- (void)make {\n  [[Widget alloc] init];\n  [[Gadget alloc] init];\n}\n@end\n"),
                    ],
                    vec![
                        objc(NodeKind::Class, "Widget", "Widget.h", 1, 3),
                        objc(NodeKind::Method, "Widget::init", "Widget.h", 2, 2),
                        objc(NodeKind::Class, "Gadget", "Gadget.h", 1, 2),
                        objc(NodeKind::Class, "Caller", "Caller.m", 1, 6),
                        caller.clone(),
                    ],
                );
                let r = UnresolvedRef {
                    from_node_id: caller.id.clone(),
                    reference_name: $name.into(),
                    reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
                    line: $line,
                    column: 2,
                    file_path: caller.file_path.clone(),
                    language: Language::Objc,
                    candidates: None,
                    row_id: None,
                    name_tail: None,
                };
                let found = ReferenceResolver::new(&ctx).resolve_one(&r);
                let target = found.as_ref().and_then(|f| ctx.get_node_by_id(&f.target_node_id));
                if $binds {
                    assert_eq!(target.as_ref().map(|n| n.qualified_name.as_str()), Some("Widget::init"));
                    assert_eq!(found.map(|f| f.confidence), Some(0.8));
                } else {
                    assert_ne!(target.as_ref().map(|n| n.qualified_name.as_str()), Some("Widget::init"));
                }
            }),)+
        ];
    };
}

objc_alloc_init_chain_cases! {
    zit_objc_alloc_init_chain_binds: ("Widget.alloc().init", 3, true),
    zit_objc_alloc_init_chain_decoy: ("Gadget.alloc().init", 4, false),
}

const BASE_H: &str =
    "#import <Foundation/Foundation.h>\n@interface Base : NSObject\n- (instancetype)init;\n@end\n";
const BASE_M: &str = "#import \"Base.h\"\n@implementation Base\n- (instancetype)init {\n    self = [super init];\n    return self;\n}\n@end\n";
const CHILD_H: &str = "#import \"Base.h\"\n@interface Child : Base\n@end\n";
const CHILD_M: &str = "#import \"Child.h\"\n@implementation Child\n- (instancetype)init {\n    self = [super init];\n    return self;\n}\n@end\n";
const OTHER_M: &str = "#import <Foundation/Foundation.h>\n@interface Other : NSObject\n@end\n@implementation Other\n- (instancetype)init {\n    self = [super init];\n    return self;\n}\n@end\n";

const PROXY_H: &str = "#import <Foundation/Foundation.h>\n@interface SDWeakProxy : NSProxy\n- (Class)class;\n- (BOOL)respondsToSelector:(SEL)aSelector;\n@end\n";
const TOKEN_H: &str = "#import <Foundation/Foundation.h>\n@interface SDPrefetchToken : NSObject\n@property (nonatomic, copy) void (^completionBlock)(void);\n@end\n";
const SDBASE_H: &str =
    "#import <Foundation/Foundation.h>\n@interface SDBase : NSObject\n- (void)prepare;\n@end\n";
const SDCACHE_H: &str = "#import \"SDBase.h\"\n@interface SDCache : SDBase\n- (void)storeWithCompletion:(void (^)(void))completionBlock image:(id)image;\n@end\n";
const SDCACHE_M: &str = "#import \"SDCache.h\"
#import \"FMResultSet.h\"
@implementation SDCache
- (void)storeWithCompletion:(void (^)(void))completionBlock image:(id)image {
    Class cls = [self class];
    [super prepare];
    [self helper];
    FMResultSet *rs = [self query];
    while ([rs next]) {
    }
    if ([image respondsToSelector:@selector(copy)]) {
    }
    completionBlock();
}
- (void)helper {
}
- (FMResultSet *)query {
    return nil;
}
@end
";

pub(crate) const CASES: &[crate::Case] = &[
    ("a_message_to_super_reaches_the_superclass_never_the_sender_or_an_unrelated_class", || {
        let base_init = objc(NodeKind::Method, "Base::init", "Base.m", 3, 6);
        let child_init = objc(NodeKind::Method, "Child::init", "Child.m", 3, 6);
        let other_init = objc(NodeKind::Method, "Other::init", "Other.m", 5, 8);
        let ctx = project(
            &[
                ("Base.h", BASE_H),
                ("Base.m", BASE_M),
                ("Child.h", CHILD_H),
                ("Child.m", CHILD_M),
                ("Other.m", OTHER_M),
            ],
            vec![
                objc(NodeKind::Class, "Base", "Base.h", 2, 4),
                objc(NodeKind::Method, "Base::init", "Base.h", 3, 3),
                objc(NodeKind::Class, "Base", "Base.m", 2, 7),
                base_init.clone(),
                objc(NodeKind::Class, "Child", "Child.h", 2, 3),
                objc(NodeKind::Class, "Child", "Child.m", 2, 7),
                child_init.clone(),
                objc(NodeKind::Class, "Other", "Other.m", 2, 3),
                objc(NodeKind::Class, "Other", "Other.m", 4, 9),
                other_init.clone(),
            ],
        );
        assert_eq!(
            call(&ctx, &child_init, "init", 4).as_deref(),
            Some("Base::init")
        );
        assert_eq!(call(&ctx, &base_init, "init", 4), None);
        assert_eq!(call(&ctx, &other_init, "init", 6), None);
    }),
    ("a_message_reaches_the_senders_hierarchy_never_a_proxy_override_or_a_property_through_c_call_syntax", || {
        let store = objc(
            NodeKind::Method,
            "SDCache::storeWithCompletion:image:",
            "Core/SDCache.m",
            4,
            14,
        );
        let ctx = project(
            &[
                ("Core/SDWeakProxy.h", PROXY_H),
                ("Core/SDPrefetchToken.h", TOKEN_H),
                ("Core/SDBase.h", SDBASE_H),
                (
                    "Core/SDBase.m",
                    "#import \"SDBase.h\"\n@implementation SDBase\n- (void)prepare {\n}\n@end\n",
                ),
                ("Core/SDCache.h", SDCACHE_H),
                ("Core/SDCache.m", SDCACHE_M),
            ],
            vec![
                objc(NodeKind::Class, "SDWeakProxy", "Core/SDWeakProxy.h", 2, 5),
                objc(
                    NodeKind::Method,
                    "SDWeakProxy::class",
                    "Core/SDWeakProxy.h",
                    3,
                    3,
                ),
                objc(
                    NodeKind::Method,
                    "SDWeakProxy::respondsToSelector:",
                    "Core/SDWeakProxy.h",
                    4,
                    4,
                ),
                objc(
                    NodeKind::Class,
                    "SDPrefetchToken",
                    "Core/SDPrefetchToken.h",
                    2,
                    4,
                ),
                objc(
                    NodeKind::Property,
                    "SDPrefetchToken::completionBlock",
                    "Core/SDPrefetchToken.h",
                    3,
                    3,
                ),
                objc(NodeKind::Class, "SDBase", "Core/SDBase.h", 2, 4),
                objc(NodeKind::Class, "SDBase", "Core/SDBase.m", 2, 5),
                objc(NodeKind::Method, "SDBase::prepare", "Core/SDBase.m", 3, 4),
                objc(NodeKind::Class, "SDCache", "Core/SDCache.h", 2, 4),
                objc(NodeKind::Class, "SDCache", "Core/SDCache.m", 3, 20),
                store.clone(),
                objc(
                    NodeKind::Method,
                    "SDCache::helper",
                    "Core/SDCache.m",
                    15,
                    16,
                ),
                objc(NodeKind::Method, "SDCache::query", "Core/SDCache.m", 17, 19),
            ],
        );
        // `[self class]` is the sender's class, never the proxy's override.
        assert_eq!(call(&ctx, &store, "class", 5), None);
        assert_eq!(
            call(&ctx, &store, "prepare", 6).as_deref(),
            Some("SDBase::prepare")
        );
        assert_eq!(
            call(&ctx, &store, "helper", 7).as_deref(),
            Some("SDCache::helper")
        );
        assert_eq!(
            call(&ctx, &store, "query", 8).as_deref(),
            Some("SDCache::query")
        );
        // `completionBlock()` calls the parameter block, never a property.
        assert_eq!(call(&ctx, &store, "completionBlock", 13), None);
    }),
    ("a_message_to_super_reaches_the_superclass_of_a_class_an_attribute_macro_opens", || {
        let h = "#import <Foundation/Foundation.h>\n#import \"KSInstallation.h\"\nNS_SWIFT_NAME(CrashInstallationStandard)\n@interface KSStandardInstallation : KSInstallation\n@end\n";
        let m = "#import \"KSStandardInstallation.h\"\n@implementation KSStandardInstallation\n- (BOOL)validate\n{\n\treturn [super validate];\n}\n@end\n";
        let validate = objc(
            NodeKind::Method,
            "KSStandardInstallation::validate",
            "src/KSStandardInstallation.m",
            3,
            6,
        );
        let ctx = project(
            &[
                ("src/KSInstallation.h", "#import <Foundation/Foundation.h>\n@interface KSInstallation : NSObject\n- (BOOL)validate;\n@end\n"),
                ("src/KSInstallation.m", "#import \"KSInstallation.h\"\n\n@implementation KSInstallation\n- (BOOL)validate\n{\n\treturn YES;\n}\n@end\n"),
                ("src/KSStandardInstallation.h", h),
                ("src/KSStandardInstallation.m", m),
            ],
            vec![
                objc(NodeKind::Class, "KSInstallation", "src/KSInstallation.h", 2, 4),
                objc(NodeKind::Class, "KSInstallation", "src/KSInstallation.m", 3, 8),
                objc(NodeKind::Method, "KSInstallation::validate", "src/KSInstallation.m", 4, 7),
                // The class node opens at the macro line above `@interface`.
                objc(NodeKind::Class, "KSStandardInstallation", "src/KSStandardInstallation.h", 3, 5),
                objc(NodeKind::Class, "KSStandardInstallation", "src/KSStandardInstallation.m", 2, 7),
                validate.clone(),
            ],
        );
        assert_eq!(
            call(&ctx, &validate, "validate", 5).as_deref(),
            Some("KSInstallation::validate")
        );
    }),
    ("a_global_is_reached_through_its_header_never_another_source_files_definition", || {
        let main = objc(NodeKind::Function, "main", "Hammerspoon/main.m", 2, 5);
        let lone = objc(NodeKind::Function, "lone", "Other/lone.m", 2, 4);
        let ctx = project(
            &[
                ("Hammerspoon/variables.h", "#import <Foundation/Foundation.h>\n\nextern NSString *MJConfigFile;\n"),
                ("Hammerspoon/variables.m", "#import \"variables.h\"\n\nNSString *MJConfigFile = @\"~/.hammerspoon/init.lua\";\n"),
                ("Hammerspoon/main.m", "#import \"variables.h\"\nint main() {\n    NSLog(@\"%@\", MJConfigFile);\n    return 0;\n}\n"),
                ("Other/lone.m", "#import <Foundation/Foundation.h>\nvoid lone() {\n    NSLog(@\"%@\", MJConfigFile);\n}\n"),
            ],
            vec![
                objc(NodeKind::Variable, "MJConfigFile", "Hammerspoon/variables.h", 3, 3),
                objc(NodeKind::Variable, "MJConfigFile", "Hammerspoon/variables.m", 3, 3),
                main.clone(),
                lone.clone(),
            ],
        );
        // The definition in variables.m is that file's own, so the header's declaration is the one candidate.
        let file_of = |from: &Node| {
            let found = target_id(&ctx, from, "MJConfigFile", EdgeKind::References, 3)?;
            ctx.get_node_by_id(&found).map(|n| n.file_path)
        };
        assert_eq!(file_of(&main).as_deref(), Some("Hammerspoon/variables.h"));
        assert_eq!(file_of(&lone).as_deref(), Some("Hammerspoon/variables.h"));
    }),
    ("a_global_another_source_file_defines_is_never_reached", || {
        let m = "#import <Foundation/Foundation.h>\n\n@implementation RCTBundleAssetImageLoader\n- (void)loadWithCompletion:(void (^)(id image))completionHandler\n{\n\tcompletionHandler(nil);\n}\n@end\n";
        let load = objc(
            NodeKind::Method,
            "RCTBundleAssetImageLoader::loadWithCompletion:",
            "Libraries/RCTBundleAssetImageLoader.m",
            4,
            7,
        );
        let ctx = project(
            &[
                (
                    "Libraries/RCTPushNotificationManager.m",
                    "#import <Foundation/Foundation.h>\n\nstatic NSString *completionHandler = nil;\n",
                ),
                ("Libraries/RCTBundleAssetImageLoader.m", m),
            ],
            vec![
                objc(
                    NodeKind::Variable,
                    "completionHandler",
                    "Libraries/RCTPushNotificationManager.m",
                    3,
                    3,
                ),
                objc(
                    NodeKind::Class,
                    "RCTBundleAssetImageLoader",
                    "Libraries/RCTBundleAssetImageLoader.m",
                    3,
                    8,
                ),
                load.clone(),
            ],
        );
        // The call is the block parameter's.
        assert_eq!(call(&ctx, &load, "completionHandler", 6), None);
    }),
    ("a_struct_a_source_file_defines_stays_in_that_file", || {
        let user = objc(NodeKind::Function, "use", "B.m", 2, 4);
        let ctx = project(
            &[
                (
                    "A.m",
                    "#import <Foundation/Foundation.h>\nstruct Point { int x; };\n",
                ),
                (
                    "B.m",
                    "#import <Foundation/Foundation.h>\nvoid use() {\n    struct Point p;\n}\n",
                ),
            ],
            vec![objc(NodeKind::Struct, "Point", "A.m", 2, 2), user.clone()],
        );
        assert_eq!(target(&ctx, &user, "Point", EdgeKind::References, 3), None);
    }),
];
