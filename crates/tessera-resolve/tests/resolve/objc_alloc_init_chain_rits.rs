//! ObjC source extraction -> index/resolve -> Store: class-message factory chains, declared return types and bases.

use crate::promoted_rits::fixture;

use ::shared_model::{Edge, EdgeKind, Node, NodeKind, ReferenceKind};
use fixture::Indexed;

fn method(index: &Indexed, file: &str, name: &str, owner: &str) -> Node {
    let node = index.named(file, name);
    assert_eq!(node.kind, NodeKind::Method);
    assert_eq!(node.qualified_name, format!("{owner}::{name}"));
    node
}

fn outer_calls(index: &Indexed, chain: &str) -> Vec<Edge> {
    let caller = method(index, "Use.m", "run", "Client");
    index
        .store
        .edges_out(&caller.id, &[EdgeKind::Calls])
        .unwrap()
        .into_iter()
        .filter(|edge| {
            edge.metadata
                .as_ref()
                .is_some_and(|meta| meta["refName"] == chain)
        })
        .collect()
}

fn assert_call(index: &Indexed, chain: &str, target: &Node, confidence: f64) {
    let calls = outer_calls(index, chain);
    assert_eq!(calls.len(), 1, "one persisted outer call {chain}: {calls:?}");
    assert_eq!(calls[0].target, target.id);
    let metadata = calls[0].metadata.as_ref().unwrap();
    assert_eq!(metadata["resolvedBy"], "instance-method");
    assert_eq!(metadata["confidence"], confidence);
}

fn assert_unlinked(index: &Indexed, chain: &str, decoy: &Node) {
    let caller = method(index, "Use.m", "run", "Client");
    let references = index
        .store
        .references_from_nodes(&[&caller.id], &[ReferenceKind::Edge(EdgeKind::Calls)])
        .unwrap();
    assert!(
        references
            .iter()
            .any(|reference| reference.reference_name == chain),
        "the actual outer call was extracted: {references:?}"
    );
    let calls = index.store.edges_out(&caller.id, &[EdgeKind::Calls]).unwrap();
    assert!(
        calls.iter().all(|edge| edge.target != decoy.id),
        "the namesake is not a target of {chain}: {calls:?}"
    );
    assert!(
        outer_calls(index, chain).is_empty(),
        "no outer call edge for {chain}: {calls:?}"
    );
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_objc_factory_chain_alloc_init_reaches_receiver_method", || {
        let index = Indexed::new("objc-factory-alloc-15569", &[
            ("Widget.h", "@interface Widget\n- (instancetype)init;\n@end\n"),
            ("Widget.m", "#import \"Widget.h\"\n@implementation Widget\n- (instancetype)init { return self; }\n@end\n"),
            ("Use.m", "#import \"Widget.h\"\n@implementation Client\n- (void)run {\n[[Widget alloc] init];\n}\n@end\n"),
        ]);
        let target = method(&index, "Widget.m", "init", "Widget");
        assert_call(&index, "Widget.alloc().init", &target, 0.8);
    }),
    ("rit_objc_factory_chain_missing_receiver_method_rejects_namesake", || {
        let index = Indexed::new("objc-factory-missing-15569", &[
            ("Gadget.h", "@interface Gadget\n@end\n"),
            ("Widget.h", "@interface Widget\n- (instancetype)init;\n@end\n"),
            ("Widget.m", "#import \"Widget.h\"\n@implementation Widget\n- (instancetype)init { return self; }\n@end\n"),
            ("Use.m", "#import \"Gadget.h\"\n#import \"Widget.h\"\n@implementation Client\n- (void)run {\n[[Gadget alloc] init];\n}\n@end\n"),
        ]);
        assert_eq!(index.named("Gadget.h", "Gadget").kind, NodeKind::Class);
        let decoy = method(&index, "Widget.m", "init", "Widget");
        assert_unlinked(&index, "Gadget.alloc().init", &decoy);
    }),
    ("rit_objc_factory_chain_instancetype_shared_selector_uses_receiver", || {
        let index = Indexed::new("objc-factory-shared-15569", &[
            ("Widget.h", "@interface Widget\n+ (instancetype)sharedWidget;\n- (void)refresh;\n@end\n"),
            ("Widget.m", "#import \"Widget.h\"\n@implementation Widget\n+ (instancetype)sharedWidget { return nil; }\n- (void)refresh { }\n@end\n"),
            ("Use.m", "#import \"Widget.h\"\n@implementation Client\n- (void)run {\n[[Widget sharedWidget] refresh];\n}\n@end\n"),
        ]);
        let factory = method(&index, "Widget.m", "sharedWidget", "Widget");
        assert_eq!(factory.return_type, None, "instancetype supplies no declared class");
        let target = method(&index, "Widget.m", "refresh", "Widget");
        assert_call(&index, "Widget.sharedWidget().refresh", &target, 0.8);
    }),
    ("rit_objc_factory_chain_declared_return_beats_receiver_namesake", || {
        let index = Indexed::new("objc-factory-return-15569", &[
            ("Engine.h", "@interface Engine\n- (void)start;\n@end\n"),
            ("Engine.m", "#import \"Engine.h\"\n@implementation Engine\n- (void)start { }\n@end\n"),
            ("Car.h", "#import \"Engine.h\"\n@interface Car\n+ (Engine *)makeEngine;\n- (void)start;\n@end\n"),
            ("Car.m", "#import \"Car.h\"\n@implementation Car\n+ (Engine *)makeEngine { return nil; }\n- (void)start { }\n@end\n"),
            ("Use.m", "#import \"Car.h\"\n@implementation Client\n- (void)run {\n[[Car makeEngine] start];\n}\n@end\n"),
        ]);
        let factory = method(&index, "Car.m", "makeEngine", "Car");
        assert_eq!(factory.return_type.as_deref(), Some("Engine"));
        let target = method(&index, "Engine.m", "start", "Engine");
        let decoy = method(&index, "Car.m", "start", "Car");
        assert_ne!(target.id, decoy.id);
        assert_call(&index, "Car.makeEngine().start", &target, 0.85);
    }),
    ("rit_objc_factory_chain_missing_declared_method_has_no_receiver_fallback", || {
        let index = Indexed::new("objc-factory-return-missing-15569", &[
            ("Engine.h", "@interface Engine\n@end\n"),
            ("Car.h", "#import \"Engine.h\"\n@interface Car\n+ (Engine *)makeEngine;\n- (void)start;\n@end\n"),
            ("Car.m", "#import \"Car.h\"\n@implementation Car\n+ (Engine *)makeEngine { return nil; }\n- (void)start { }\n@end\n"),
            ("Use.m", "#import \"Car.h\"\n@implementation Client\n- (void)run {\n[[Car makeEngine] start];\n}\n@end\n"),
        ]);
        assert_eq!(index.named("Engine.h", "Engine").kind, NodeKind::Class);
        let factory = method(&index, "Car.m", "makeEngine", "Car");
        assert_eq!(factory.return_type.as_deref(), Some("Engine"));
        let decoy = method(&index, "Car.m", "start", "Car");
        assert_unlinked(&index, "Car.makeEngine().start", &decoy);
    }),
    ("rit_objc_factory_chain_alloc_init_reaches_real_superclass", || {
        let index = Indexed::new("objc-factory-base-15569", &[
            ("Base.h", "@interface Base\n- (instancetype)init;\n@end\n"),
            ("Base.m", "#import \"Base.h\"\n@implementation Base\n- (instancetype)init { return self; }\n@end\n"),
            ("Sub.h", "#import \"Base.h\"\n@interface Sub : Base\n@end\n"),
            ("Use.m", "#import \"Sub.h\"\n@implementation Client\n- (void)run {\n[[Sub alloc] init];\n}\n@end\n"),
        ]);
        let base = index.named("Base.h", "Base");
        let sub = index.named("Sub.h", "Sub");
        assert_eq!((base.kind, sub.kind), (NodeKind::Class, NodeKind::Class));
        let inheritance = index.store.edges_out(&sub.id, &[EdgeKind::Extends]).unwrap();
        assert!(
            inheritance.iter().any(|edge| edge.target == base.id),
            "actual extracted superclass relationship: {inheritance:?}"
        );
        let target = method(&index, "Base.m", "init", "Base");
        assert_call(&index, "Sub.alloc().init", &target, 0.8);
    }),
];
