use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_an_explicitly_empty_resolve_languages_list_answers_no_language_even_when_languages_names_one", || {
        // index.ts `frameworksByLanguage` uses `resolveLanguages` when it is given, else `languages`: an empty override is
        // given, so the framework resolves nothing.
        // The claimed spelling `zz_claimed_only` names no node, so only the framework could answer it: the empty override
        // leaves no edge, and the same fake without the override answers it (the positive control, against vacuity).
        let (_, target) = target_ctx();
        let answering = |resolve_languages: Option<&[Language]>| {
            let log: Log = Default::default();
            let mut fake = Fake::new("none")
                .languages(&[Language::Swift])
                .claims("zz_claimed_only")
                .answers("zz_claimed_only", &target.id, 0.8)
                .logged(log.clone());
            if let Some(list) = resolve_languages {
                fake = fake.resolve_languages(list);
            }
            let mut registry = FrameworkRegistry::default();
            registry.register(Arc::new(fake));
            let built = Project::new()
                .src("App/Caller.swift", "func caller() { zz_claimed_only() }\n")
                .node(target.clone())
                .build_with(registry);
            (built, log)
        };
        let none: &[Language] = &[];
        let (empty, empty_log) = answering(Some(none));
        assert!(empty.targets("caller", EdgeKind::Calls).is_empty());
        let asked = empty_log.lock().expect("the log").clone();
        assert!(asked.iter().all(|c| !c.starts_with("resolve:")), "{asked:?}");
        let (positive, positive_log) = answering(None);
        assert_eq!(
            positive.targets("caller", EdgeKind::Calls),
            ["App/Target.swift:zz_target"]
        );
        let asked = positive_log.lock().expect("the log").clone();
        assert!(asked.iter().any(|c| c == "resolve:zz_claimed_only"), "{asked:?}");
    }),
    ("rit_a_fake_framework_answer_persists_with_its_kind_and_metadata_through_a_store_batch", || {
        // Custom-fake composition, labelled as such: the fake resolves in memory through the driver (`Project`), then
        // `persist` writes the nodes and the edges `create_edges` made with `StoreBatch` and reads them back.
        // The separate store-backed test composition (`store_run`) uses the default registry and cannot carry a fake.
        let (_, target) = target_ctx();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("first")
                .languages(&[Language::Swift])
                .claims("zz_store")
                .answers("zz_store", &target.id, 0.8),
        ));
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_store() }\n")
            .node(target)
            .build_with(registry);
        let made = built.edge("caller", "zz_target", EdgeKind::Calls).expect("the in-memory call").clone();
        let persisted = persist(&built);
        let stored = persisted
            .iter()
            .find(|e| e.source == made.source && e.target == made.target && e.kind == EdgeKind::Calls)
            .expect("the persisted call");
        assert_eq!(stored.metadata, made.metadata);
        assert_eq!(
            stored.metadata.as_ref().and_then(|m| m.get("framework")).and_then(|v| v.as_str()),
            Some("first")
        );
    }),
    ("rit_part_a_resolve_languages_override_answers_a_reference_in_a_language_it_lists", || {
        // Fork index.ts 1729–1737: `frameworksByLanguage` reads `resolveLanguages` when it is given, else `languages`.
        let decoy = hand_node(NodeKind::Function, "zz_ov_decoy", "zz_ov_decoy", "App/Decoy.swift", Language::Swift, 1);
        let log: Log = Default::default();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("override")
                .languages(&[Language::Typescript])
                .resolve_languages(&[Language::Swift])
                .claims("zz_ov")
                .answers("zz_ov", &decoy.id, 0.8)
                .logged(log.clone()),
        ));
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_ov() }\n")
            .node(decoy)
            .build_with(registry);
        assert_eq!(built.targets("caller", EdgeKind::Calls), ["App/Decoy.swift:zz_ov_decoy"]);
        let asked = log.lock().expect("the log").clone();
        assert!(asked.iter().any(|c| c == "resolve:zz_ov"), "{asked:?}");
    }),
    ("rit_part_a_resolve_languages_override_does_not_ask_the_framework_for_an_unlisted_language", || {
        let decoy = hand_node(NodeKind::Function, "zz_ov_decoy", "zz_ov_decoy", "App/Decoy.swift", Language::Swift, 1);
        let log: Log = Default::default();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("override")
                .languages(&[Language::Typescript])
                .resolve_languages(&[Language::Swift])
                .claims("zz_ov")
                .answers("zz_ov", &decoy.id, 0.8)
                .logged(log.clone()),
        ));
        let built = Project::new()
            .src("App/Caller.ts", "function caller() { zz_ov(); }\n")
            .node(decoy)
            .build_with(registry);
        assert!(built.targets("caller", EdgeKind::Calls).is_empty());
        let asked = log.lock().expect("the log").clone();
        assert!(asked.iter().all(|c| !c.starts_with("resolve:")), "{asked:?}");
    }),
    ("rit_part_a_a_framework_that_lists_no_language_answers_a_reference_in_any_language", || {
        let decoy = hand_node(NodeKind::Function, "zz_uni_decoy", "zz_uni_decoy", "App/Decoy.ts", Language::Typescript, 1);
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("universal").claims("zz_uni").answers("zz_uni", &decoy.id, 0.8),
        ));
        let built = Project::new()
            .src("App/Caller.ts", "function caller() { zz_uni(); }\n")
            .node(decoy)
            .build_with(registry);
        assert_eq!(built.targets("caller", EdgeKind::Calls), ["App/Decoy.ts:zz_uni_decoy"]);
    }),
    ("rit_part_a_framework_extraction_references_keep_their_order_across_frameworks_and_their_identity", || {
        let r1 = reference("fn:App/A.swift:one:1", "first", ReferenceKind::Edge(EdgeKind::Calls), Language::Swift, "App/A.swift", 3);
        let r2 = reference("fn:App/A.swift:one:1", "second", ReferenceKind::FunctionRef, Language::Swift, "App/A.swift", 4);
        let r3 = reference("fn:App/A.swift:two:9", "third", ReferenceKind::Edge(EdgeKind::Imports), Language::Swift, "App/A.swift", 9);
        let items = list(vec![
            Fake::new("one").languages(&[Language::Swift]).extracts_reference(r1.clone()).extracts_reference(r2.clone()),
            Fake::new("two").languages(&[Language::Swift]).extracts_reference(r3.clone()),
        ]);
        let found = extract_frameworks("App/A.swift", "", Language::Swift, &items);
        assert_eq!(found.references, vec![r1, r2, r3]);
    }),
];
