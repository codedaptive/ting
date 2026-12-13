use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("the_bridge_is_not_detected_by_swift_alone", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("A.swift", "");
        assert_eq!(bridge().detect(&ctx), Ok(false));
    }),
    ("the_bridge_is_detected_by_swift_and_an_objc_implementation", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("A.swift", "");
        ctx.add_file("B.m", "");
        assert_eq!(bridge().detect(&ctx), Ok(true));
    }),
    ("the_bridge_is_detected_by_swift_and_an_objc_plus_plus_implementation", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("A.swift", "");
        ctx.add_file("B.mm", "");
        assert_eq!(bridge().detect(&ctx), Ok(true));
    }),
    ("the_bridge_is_not_detected_by_an_objc_header_alone", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("A.swift", "");
        ctx.add_file("B.h", "");
        assert_eq!(bridge().detect(&ctx), Ok(false));
    }),
    ("the_bridge_detection_reads_the_index_and_not_the_disk", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("A.swift", "");
        ctx.add_disk_file("B.m", "");
        assert_eq!(bridge().detect(&ctx), Ok(false));
    }),
    ("the_bridge_claims_selector_shaped_names_only", || {
        let bridge = bridge();
        assert!(bridge.claims_reference("fooWithBar:"));
        assert!(bridge.claims_reference("tableView:didSelectRowAtIndexPath:"));
        assert!(bridge.claims_reference("setName:"));
        assert!(!bridge.claims_reference("foo"));
        assert!(!bridge.claims_reference("init"));
    }),
    ("part_b_default_registry_contains_the_bridge", || {
        let default = FrameworkRegistry::default();
        assert!(
            default.get("swift-objc-bridge").is_some(),
            "the default registry holds no swift-objc-bridge resolver"
        );
    }),
    ("a_swift_call_reaches_the_objc_method_its_bridged_base_name_names", || {
        let built = Project::new()
            .src("Sources/Caller.swift", "import Foundation\n\nfunc load(cache: Cache) {\n    _ = cache.fetchEntry(forKey: \"x\")\n}\n")
            .indexed("Sources/Cache.h", CACHE_H)
            .node(hand_node(NodeKind::Class, "Cache", "Cache", "Sources/Cache.h", Language::Objc, 1))
            .indexed("Sources/Cache.m", "@implementation Cache\n- (id)fetchEntryForKey:(NSString *)key {\n    return nil;\n}\n@end\n")
            .node(objc_method("fetchEntryForKey:", "Sources/Cache.m", 2))
            .build();
        assert_eq!(built.targets("load", EdgeKind::Calls), ["Sources/Cache.m:fetchEntryForKey:"]);
    }),
    ("the_bridged_swift_to_objc_edge_names_its_framework_and_confidence", || {
        let built = Project::new()
            .src("Sources/Caller.swift", "import Foundation\n\nfunc load(cache: Cache) {\n    _ = cache.fetchEntry(forKey: \"x\")\n}\n")
            .indexed("Sources/Cache.h", CACHE_H)
            .node(hand_node(NodeKind::Class, "Cache", "Cache", "Sources/Cache.h", Language::Objc, 1))
            .indexed("Sources/Cache.m", CACHE_M)
            .node(objc_method("fetchEntryForKey:", "Sources/Cache.m", 2))
            .build();
        let edge = built.edge("load", "fetchEntryForKey:", EdgeKind::Calls).expect("the bridged edge");
        let meta = edge.metadata.as_ref().expect("edge metadata");
        assert_eq!(meta.get("framework").and_then(|v| v.as_str()), Some("swift-objc-bridge"));
        assert_eq!(meta.get("resolvedBy").and_then(|v| v.as_str()), Some("framework"));
        assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.6));
    }),
    ("an_objc_selector_reaches_the_swift_method_marked_objc_through_the_driver", || {
        // The reference's source is the caller's node ID (the grammar's `from_node_id`), not its name.
        let caller = objc_method("drawChart", "Sources/Caller.m", 3);
        let caller_id = caller.id.clone();
        let built = Project::new()
            .src("Sources/Chart.swift", "import UIKit\nclass Chart {\n    @objc func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n}\n")
            .indexed("Sources/Caller.m", CALLER_M)
            .node(caller)
            .objc_call(&caller_id, "animateWithXAxisDuration:yAxisDuration:", "Sources/Caller.m", 4)
            .build();
        assert_eq!(built.targets("drawChart", EdgeKind::Calls), ["Sources/Chart.swift:Chart::animate"]);
    }),
];
