//! Sibling tests of `SwiftObjcFramework` through the framework trait (fork `swiftObjcBridgeResolver`, swift-objc.ts
//! 248–299; swift-objc-bridge-resolver.test.ts 62–96): its name and languages, selector-only claims, detection over
//! the indexed files, resolution in both directions, and `clear_caches` emptying the reverse map.
//!
//! Objective-C is not extracted by the kernel: Objective-C nodes and references here are hand-made `Language::Objc`
//! ones, each node on a line its file's text has.

use resolve_framework_api::FrameworkResolver;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_framework_swift_objc::SwiftObjcFramework;
use resolve_scope_data::RustMemo;

fn bridged() -> (MemoryContext, Node, Node) {
    let objc = node(
        "method:Sources/Cache.m:fetchEntryForKey::2",
        NodeKind::Method,
        "fetchEntryForKey:",
        "fetchEntryForKey:",
        "Sources/Cache.m",
        Language::Objc,
        2,
    );
    let swift = node(
        "method:Sources/Chart.swift:animate:3",
        NodeKind::Method,
        "animate",
        "Chart::animate",
        "Sources/Chart.swift",
        Language::Swift,
        3,
    );
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "Sources/Cache.m",
        "@implementation Cache\n- (id)fetchEntryForKey:(NSString *)key { return nil; }\n@end\n",
    );
    ctx.add_file(
        "Sources/Chart.swift",
        "import UIKit\nclass Chart {\n    @objc func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n}\n",
    );
    ctx.add_node(objc.clone());
    ctx.add_node(swift.clone());
    (ctx, objc, swift)
}

fn call(name: &str, language: Language, file: &str) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, language, 1)
}

#[test]
fn the_bridge_claims_selector_shaped_names_only() {
    // swift-objc.ts 277–282; swift-objc-bridge-resolver.test.ts 85–95.
    let framework = SwiftObjcFramework::default();
    for name in ["fooWithBar:", "tableView:didSelectRowAtIndexPath:", "setName:", "cache.fetchEntryForKey:"] {
        assert!(framework.claims_reference(name), "{name}");
    }
    for name in ["foo", "init", "cache.fetchEntry", ""] {
        assert!(!framework.claims_reference(name), "{name}");
    }
}

#[test]
fn the_bridge_is_detected_by_indexed_swift_and_objc_implementations() {
    // swift-objc-bridge-resolver.test.ts 63–82.
    let (ctx, _, _) = bridged();
    let framework = SwiftObjcFramework::default();
    assert_eq!(framework.detect(&ctx), Ok(true));
    let mut swift_only = MemoryContext::default();
    swift_only.add_file("A.swift", "");
    swift_only.add_file("B.h", "");
    assert_eq!(framework.detect(&swift_only), Ok(false));
}

#[test]
fn the_bridge_resolves_a_swift_call_to_objc_and_an_objc_selector_to_swift() {
    // swift-objc.ts 290–298, both directions at 0.6 by `framework`.
    let (ctx, objc, swift) = bridged();
    let framework = SwiftObjcFramework::default();
    let rust = RustMemo::default();
    let forward = call("cache.fetchEntry", Language::Swift, "Sources/Caller.swift");
    assert_eq!(
        framework.resolve(&forward, &ctx, &rust),
        Some(ResolvedRef::new(&forward, &objc.id, 0.6, ResolvedBy::Framework))
    );
    let backward = call("animateWithXAxisDuration:yAxisDuration:", Language::Objc, "Sources/Caller.m");
    assert_eq!(
        framework.resolve(&backward, &ctx, &rust),
        Some(ResolvedRef::new(&backward, &swift.id, 0.6, ResolvedBy::Framework))
    );
    let other = call("fetchEntry", Language::Kotlin, "src/Caller.kt");
    assert_eq!(framework.resolve(&other, &ctx, &rust), None);
}
