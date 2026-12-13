use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_b4_the_store_persists_the_swift_to_objc_bridge_edge_and_reads_it_back_by_exact_ids", || {
        let cache_m = objc_method("fetchEntryForKey:", "Sources/Cache.m", 2);
        let stored = store_run(
            &[("Sources/Caller.swift", SWIFT_CALLER)],
            &[
                ("Sources/Cache.h", CACHE_H, Language::Objc, vec![hand_node(NodeKind::Class, "Cache", "Cache", "Sources/Cache.h", Language::Objc, 1)]),
                ("Sources/Cache.m", CACHE_M, Language::Objc, vec![cache_m.clone()]),
            ],
        );
        let load = stored.nodes.iter().find(|n| n.name == "load").expect("the Swift caller").id.clone();
        let modelled = |p: &&UnresolvedReference| p.from_node_id == load && p.reference_name.contains("fetchEntry");
        let pending: Vec<_> = stored.pending_before.iter().filter(modelled).collect();
        assert_eq!(pending.len(), 1, "{:?}", stored.pending_before);
        assert_eq!(stored.pending_after.iter().filter(modelled).count(), 0, "the resolved reference left pending");
        let edges: Vec<&Edge> = stored
            .edges
            .iter()
            .filter(|e| e.source == load && e.target == cache_m.id && e.kind == EdgeKind::Calls)
            .collect();
        assert_eq!(edges.len(), 1, "{:?}", stored.edges);
        let edge = edges[0];
        let meta = edge.metadata.as_ref().expect("edge metadata");
        assert_eq!(meta.get("framework").and_then(|v| v.as_str()), Some("swift-objc-bridge"));
        assert_eq!(meta.get("resolvedBy").and_then(|v| v.as_str()), Some("framework"));
        assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.6));
        assert_eq!(meta.get("refName").and_then(|v| v.as_str()), Some(pending[0].reference_name.as_str()));
        assert_eq!(edge.line, Some(pending[0].line));
        assert_eq!(edge.column, Some(pending[0].column));
        assert!(edge.provenance.is_none(), "the store driver sets no provenance");
    }),
    ("rit_b4_the_store_persists_the_objc_to_swift_bridge_edge_and_reads_it_back_by_exact_ids", || {
        let caller = objc_method("drawChart", "Sources/Caller.m", 3);
        let modelled_call = reference(&caller.id, ANIMATE_SELECTOR, ReferenceKind::Edge(EdgeKind::Calls), Language::Objc, "Sources/Caller.m", 4);
        let stored = store_run_with_refs(
            &[("Sources/Chart.swift", CHART)],
            &[("Sources/Caller.m", CALLER_M, Language::Objc, vec![caller.clone()])],
            std::slice::from_ref(&modelled_call),
        );
        let animate = stored.nodes.iter().find(|n| n.name == "animate").expect("the Swift method").id.clone();
        let modelled = |p: &&UnresolvedReference| p.from_node_id == caller.id && p.reference_name == ANIMATE_SELECTOR;
        assert_eq!(stored.pending_before.iter().filter(modelled).count(), 1, "{:?}", stored.pending_before);
        assert_eq!(stored.pending_after.iter().filter(modelled).count(), 0, "the resolved reference left pending");
        let edges: Vec<&Edge> = stored
            .edges
            .iter()
            .filter(|e| e.source == caller.id && e.target == animate && e.kind == EdgeKind::Calls)
            .collect();
        assert_eq!(edges.len(), 1, "{:?}", stored.edges);
        let edge = edges[0];
        let meta = edge.metadata.as_ref().expect("edge metadata");
        assert_eq!(meta.get("framework").and_then(|v| v.as_str()), Some("swift-objc-bridge"));
        assert_eq!(meta.get("resolvedBy").and_then(|v| v.as_str()), Some("framework"));
        assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.6));
        assert_eq!(meta.get("refName").and_then(|v| v.as_str()), Some(ANIMATE_SELECTOR));
        assert_eq!(edge.line, Some(4));
        assert_eq!(edge.column, Some(0));
        assert!(edge.provenance.is_none(), "the store driver sets no provenance");
    }),
    ("rit_b4_beside_a_bridged_call_a_store_call_to_an_unrelated_rust_function_stays_unbridged", || {
        let cache_m = objc_method("fetchEntryForKey:", "Sources/Cache.m", 2);
        let stored = store_run(
            &[
                ("Sources/Caller.swift", "import Foundation\n\nfunc load(cache: Cache) {\n    _ = cache.fetchEntry(forKey: \"x\")\n    play()\n}\n"),
                ("src/lib.rs", "pub fn play() {}\n"),
            ],
            &[
                ("Sources/Cache.h", CACHE_H, Language::Objc, vec![hand_node(NodeKind::Class, "Cache", "Cache", "Sources/Cache.h", Language::Objc, 1)]),
                ("Sources/Cache.m", CACHE_M, Language::Objc, vec![cache_m.clone()]),
            ],
        );
        let load = stored.nodes.iter().find(|n| n.name == "load").expect("the Swift caller").id.clone();
        let targets: Vec<&str> = stored
            .edges
            .iter()
            .filter(|e| e.source == load && e.kind == EdgeKind::Calls)
            .map(|e| e.target.as_str())
            .collect();
        assert_eq!(targets, [cache_m.id.as_str()], "{:?}", stored.edges);
    }),
    ("rit_a_store_written_swift_to_objc_edge_keeps_its_framework_and_confidence", || {
        let cache_m = objc_method("fetchEntryForKey:", "Sources/Cache.m", 2);
        let target = cache_m.id.clone();
        let edges: Vec<Edge> = store_edges(
            &[("Sources/Caller.swift", "import Foundation\n\nfunc load(cache: Cache) {\n    _ = cache.fetchEntry(forKey: \"x\")\n}\n")],
            &[
                ("Sources/Cache.h", "@interface Cache : NSObject\n@end\n", Language::Objc, vec![hand_node(NodeKind::Class, "Cache", "Cache", "Sources/Cache.h", Language::Objc, 1)]),
                ("Sources/Cache.m", "@implementation Cache\n- (id)fetchEntryForKey:(NSString *)key { return nil; }\n@end\n", Language::Objc, vec![cache_m]),
            ],
        );
        let bridged: Vec<&Edge> = edges
            .iter()
            .filter(|e| e.target == target && e.kind == EdgeKind::Calls)
            .collect();
        assert_eq!(bridged.len(), 1, "{edges:?}");
        let meta = bridged[0].metadata.as_ref().expect("edge metadata");
        assert_eq!(meta.get("framework").and_then(|v| v.as_str()), Some("swift-objc-bridge"));
        assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.6));
    }),
    ("rit_a_store_written_swift_call_to_an_unrelated_rust_function_makes_no_call_edge", || {
        // `play` exists only in Rust: the ordinary name match may not cross into another code family, and the bridge
        // answers only Objective-C selectors and their Swift bases.
        let edges = store_edges(
            &[
                ("Sources/Caller.swift", "func caller() { play() }\n"),
                ("src/lib.rs", "pub fn play() {}\n"),
            ],
            &[],
        );
        assert!(edges.iter().all(|e| e.kind != EdgeKind::Calls), "{edges:?}");
    }),
];
