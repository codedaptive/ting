use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("a_swift_frameworks_refuse_an_objective_c_reference_so_a_namesake_protocol_stays_with_its_header", || {
        let ctx = with_nodes(
            &[("Sources/SDDiskCache.h", SD_HEADER)],
            vec![hand_node(NodeKind::Protocol, "SDDiskCache", "SDDiskCache", "Sources/SDDiskCache.h", Language::Objc, 1)],
        );
        let r = reference("fn:cls", "SDDiskCache", ReferenceKind::Edge(EdgeKind::Implements), Language::Objc, "Sources/SDDiskCache.h", 3);
        for name in ["swiftui", "uikit", "vapor"] {
            let swift = FrameworkRegistry::default().get(name).expect("the swift resolver");
            assert!(swift.resolve(&r, &ctx, &RustMemo::default()).is_none(), "{name} answered");
        }
    }),
    ("b3_a_modelled_header_selects_its_declaring_protocol_through_the_driver", || {
        let protocol = hand_node(NodeKind::Protocol, "SDDiskCache", "SDDiskCache", "Sources/SDDiskCache.h", Language::Objc, 1);
        let caller = hand_node(NodeKind::Class, "SDDiskCache", "SDDiskCache", "Sources/SDDiskCache.h", Language::Objc, 3);
        let extension = hand_node(NodeKind::Class, "SDDiskCache", "SDDiskCache", "Sources/SDDiskCache.h", Language::Objc, 5);
        let copy = hand_node(NodeKind::Protocol, "SDDiskCache", "SDDiskCache", "Sources/include/SDDiskCache.h", Language::Objc, 1);
        let mut ctx = MemoryContext::default();
        ctx.add_file("Sources/ContentView.swift", SWIFTUI_SOURCE);
        ctx.add_file("Sources/SDDiskCache.h", SD_HEADER);
        ctx.add_file("Sources/include/SDDiskCache.h", SD_HEADER);
        for n in [&protocol, &caller, &extension, &copy] {
            ctx.add_node(n.clone());
        }
        let r = objc_conforms(&caller.id, 3);
        let resolver = ReferenceResolver::new(&ctx).with_frameworks(FrameworkRegistry::default());
        let got = resolver.resolve_one(&r).expect("the declaring protocol");
        assert_eq!(got.target_node_id, protocol.id);
        assert_eq!(got.resolved_by, ResolvedBy::QualifiedName);
        assert_eq!(got.confidence, 0.8);
        assert_eq!(got.original, r);
    }),
    ("rit_b3_the_store_driver_selects_the_same_declaring_protocol_and_persists_its_edge", || {
        let protocol = hand_node(NodeKind::Protocol, "SDDiskCache", "SDDiskCache", "Sources/SDDiskCache.h", Language::Objc, 1);
        let caller = hand_node(NodeKind::Class, "SDDiskCache", "SDDiskCache", "Sources/SDDiskCache.h", Language::Objc, 3);
        let extension = hand_node(NodeKind::Class, "SDDiskCache", "SDDiskCache", "Sources/SDDiskCache.h", Language::Objc, 5);
        let copy = hand_node(NodeKind::Protocol, "SDDiskCache", "SDDiskCache", "Sources/include/SDDiskCache.h", Language::Objc, 1);
        let stored = store_run_with_refs(
            &[("Sources/ContentView.swift", SWIFTUI_SOURCE)],
            &[
                ("Sources/SDDiskCache.h", SD_HEADER, Language::Objc, vec![protocol.clone(), caller.clone(), extension]),
                ("Sources/include/SDDiskCache.h", SD_HEADER, Language::Objc, vec![copy]),
            ],
            &[objc_conforms(&caller.id, 3)],
        );
        let modelled = |p: &&UnresolvedReference| p.from_node_id == caller.id && p.reference_name == "SDDiskCache";
        assert_eq!(stored.pending_before.iter().filter(modelled).count(), 1, "{:?}", stored.pending_before);
        assert_eq!(stored.pending_after.iter().filter(modelled).count(), 0, "the resolved reference left pending");
        let targets: Vec<&str> = stored
            .edges
            .iter()
            .filter(|e| e.source == caller.id && e.kind == EdgeKind::Implements)
            .map(|e| e.target.as_str())
            .collect();
        assert_eq!(targets, [protocol.id.as_str()], "{:?}", stored.edges);
    }),
];
