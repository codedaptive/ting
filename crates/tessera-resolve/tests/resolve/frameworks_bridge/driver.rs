use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("b4_a_swift_call_bridges_to_the_objc_method_by_exact_ids_and_metadata_through_the_driver", || {
        let cache_m = objc_method("fetchEntryForKey:", "Sources/Cache.m", 2);
        let built = Project::new()
            .src("Sources/Caller.swift", SWIFT_CALLER)
            .indexed("Sources/Cache.h", CACHE_H)
            .node(hand_node(NodeKind::Class, "Cache", "Cache", "Sources/Cache.h", Language::Objc, 1))
            .indexed("Sources/Cache.m", CACHE_M)
            .node(cache_m.clone())
            .build();
        let load = built.named("load").first().expect("the Swift caller").id.clone();
        let found = built
            .resolved()
            .iter()
            .find(|r| r.target_node_id == cache_m.id)
            .expect("the bridged answer");
        assert_eq!(found.original.from_node_id, load);
        assert_eq!(found.resolved_by, ResolvedBy::Framework);
        assert_eq!(found.confidence, 0.6);
        let edges: Vec<&Edge> = built
            .all_edges()
            .iter()
            .filter(|e| e.source == load && e.target == cache_m.id && e.kind == EdgeKind::Calls)
            .collect();
        assert_eq!(edges.len(), 1, "{:?}", built.all_edges());
        let edge = edges[0];
        let meta = edge.metadata.as_ref().expect("edge metadata");
        assert_eq!(meta.get("framework").and_then(|v| v.as_str()), Some("swift-objc-bridge"));
        assert_eq!(meta.get("resolvedBy").and_then(|v| v.as_str()), Some("framework"));
        assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.6));
        assert_eq!(meta.get("refName").and_then(|v| v.as_str()), Some(found.original.reference_name.as_str()));
        assert!(meta.get("refKind").is_none(), "a Calls reference carries no refKind");
        assert_eq!(edge.line, Some(found.original.line));
        assert_eq!(edge.column, Some(found.original.column));
        assert!(edge.provenance.is_none(), "the driver sets no provenance");
    }),
    ("b4_an_objc_selector_bridges_to_the_swift_method_by_exact_ids_and_metadata_through_the_driver", || {
        let caller = objc_method("drawChart", "Sources/Caller.m", 3);
        let caller_id = caller.id.clone();
        let built = Project::new()
            .src("Sources/Chart.swift", CHART)
            .indexed("Sources/Caller.m", CALLER_M)
            .node(caller)
            .objc_call(&caller_id, ANIMATE_SELECTOR, "Sources/Caller.m", 4)
            .build();
        let animate = built.named("animate").first().expect("the Swift method").id.clone();
        let expected = reference(&caller_id, ANIMATE_SELECTOR, ReferenceKind::Edge(EdgeKind::Calls), Language::Objc, "Sources/Caller.m", 4);
        let found = built
            .resolved()
            .iter()
            .find(|r| r.target_node_id == animate)
            .expect("the bridged answer");
        assert_eq!(found.original, expected);
        assert_eq!(found.resolved_by, ResolvedBy::Framework);
        assert_eq!(found.confidence, 0.6);
        let edges: Vec<&Edge> = built
            .all_edges()
            .iter()
            .filter(|e| e.source == caller_id && e.target == animate && e.kind == EdgeKind::Calls)
            .collect();
        assert_eq!(edges.len(), 1, "{:?}", built.all_edges());
        let edge = edges[0];
        let meta = edge.metadata.as_ref().expect("edge metadata");
        assert_eq!(meta.get("framework").and_then(|v| v.as_str()), Some("swift-objc-bridge"));
        assert_eq!(meta.get("resolvedBy").and_then(|v| v.as_str()), Some("framework"));
        assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.6));
        assert_eq!(meta.get("refName").and_then(|v| v.as_str()), Some(ANIMATE_SELECTOR));
        assert!(meta.get("refKind").is_none(), "a Calls reference carries no refKind");
        assert_eq!(edge.line, Some(4));
        assert_eq!(edge.column, Some(0));
        assert!(edge.provenance.is_none(), "the driver sets no provenance");
    }),
];
