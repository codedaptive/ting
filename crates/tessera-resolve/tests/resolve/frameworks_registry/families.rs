use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_framework_reference_answer_may_not_cross_into_another_code_family", || {
        let rust_target = hand_node(NodeKind::Function, "zz_rust", "zz_rust", "src/lib.rs", Language::Rust, 1);
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("bridge-like")
                .languages(&[Language::Swift])
                .claims("zz_ref_rust")
                .answers("zz_ref_rust", &rust_target.id, 0.8),
        ));
        let mut ctx = MemoryContext::default();
        ctx.add_file("App/Caller.swift", "let v = zz_ref_rust\n");
        ctx.add_node(rust_target);
        let reference_ref = reference(
            "fn:App/Caller.swift:caller:1",
            "zz_ref_rust",
            ReferenceKind::Edge(EdgeKind::References),
            Language::Swift,
            "App/Caller.swift",
            1,
        );
        let resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
        assert!(resolver.resolve_one(&reference_ref).is_none());
    }),
    ("rit_a_framework_answer_names_its_framework_on_the_edge", || {
        let (_, target) = target_ctx();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("named")
                .languages(&[Language::Swift])
                .claims("zz_named")
                .answers("zz_named", &target.id, 0.8),
        ));
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_named() }\n")
            .node(target)
            .build_with(registry);
        let edge = built.edge("caller", "zz_target", EdgeKind::Calls).expect("the framework edge");
        assert_eq!(edge.metadata.as_ref().and_then(|m| m.get("framework")).and_then(|v| v.as_str()), Some("named"));
        assert_eq!(edge.metadata.as_ref().and_then(|m| m.get("resolvedBy")).and_then(|v| v.as_str()), Some("framework"));
    }),
    ("rit_a_framework_candidate_wins_an_equal_confidence_tie_with_the_ordinary_name_match", || {
        // Framework candidates precede the name match, and higher_confidence keeps the first on equal scores.
        // Two ordinary copies of `zz_tie`, one beside the caller and one in another directory, make the nearby copy
        // uniquely closest, which match_by_exact_name scores at 0.8. The framework-free control reads that score.
        let decoy = hand_node(NodeKind::Function, "zz_tie_decoy", "zz_tie_decoy", "App/Decoy.swift", Language::Swift, 1);
        let decoy_id = decoy.id.clone();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("tied")
                .languages(&[Language::Swift])
                .claims("zz_tie")
                .answers("zz_tie", &decoy_id, 0.8),
        ));
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_tie() }\n")
            .src("App/Target.swift", "func zz_tie() {}\n")
            .src("Other/Target.swift", "func zz_tie() {}\n")
            .node(decoy)
            .build_with(registry);
        let answer = built.resolved().iter().find(|r| r.original.reference_name == "zz_tie").expect("an answer");
        assert_eq!(answer.target_node_id, decoy_id);
        assert_eq!(answer.confidence, 0.8);
        assert_eq!(answer.metadata.as_ref().and_then(|m| m.get("framework")).and_then(|v| v.as_str()), Some("tied"));
        let ordinary = Project::new()
            .src("App/Caller.swift", "func caller() { zz_tie() }\n")
            .src("App/Target.swift", "func zz_tie() {}\n")
            .src("Other/Target.swift", "func zz_tie() {}\n")
            .build();
        let beside_caller = ordinary
            .named("zz_tie")
            .into_iter()
            .find(|n| n.file_path == "App/Target.swift")
            .expect("the copy beside the caller")
            .id
            .clone();
        let found = ordinary.resolved().iter().find(|r| r.original.reference_name == "zz_tie").expect("an ordinary answer");
        assert_eq!(found.target_node_id, beside_caller);
        assert_eq!(found.resolved_by, ResolvedBy::ExactMatch);
        assert_eq!(found.confidence, 0.8);
    }),
    ("rit_a_higher_ordinary_name_match_beats_a_lower_framework_candidate", || {
        // The singleton name match (0.9, match_by_exact_name.rs 146–159) against a framework answer at 0.75: the strictly
        // higher candidate wins.
        let decoy = hand_node(NodeKind::Function, "zz_low_decoy", "zz_low_decoy", "App/Decoy.swift", Language::Swift, 1);
        let decoy_id = decoy.id.clone();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("lower")
                .languages(&[Language::Swift])
                .claims("zz_low")
                .answers("zz_low", &decoy_id, 0.75),
        ));
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_low() }\n")
            .src("App/Target.swift", "func zz_low() {}\n")
            .node(decoy)
            .build_with(registry);
        assert_eq!(built.targets("caller", EdgeKind::Calls), ["App/Target.swift:zz_low"]);
    }),
    ("rit_a_framework_candidate_above_the_ordinary_name_match_wins", || {
        // The ordinary name match is the closest copy of `zz_high`, at 0.8 (the tie test above), so the framework's 0.85 is
        // strictly higher. The control asks the same project with no framework, so the 0.8 is read.
        let decoy = hand_node(NodeKind::Function, "zz_high_decoy", "zz_high_decoy", "App/Decoy.swift", Language::Swift, 1);
        let decoy_id = decoy.id.clone();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("higher")
                .languages(&[Language::Swift])
                .claims("zz_high")
                .answers("zz_high", &decoy_id, 0.85),
        ));
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_high() }\n")
            .src("App/Target.swift", "func zz_high() {}\n")
            .src("Other/Target.swift", "func zz_high() {}\n")
            .node(decoy)
            .build_with(registry);
        assert_eq!(built.targets("caller", EdgeKind::Calls), ["App/Decoy.swift:zz_high_decoy"]);
        let ordinary = Project::new()
            .src("App/Caller.swift", "func caller() { zz_high() }\n")
            .src("App/Target.swift", "func zz_high() {}\n")
            .src("Other/Target.swift", "func zz_high() {}\n")
            .build();
        let beside_caller = ordinary
            .named("zz_high")
            .into_iter()
            .find(|n| n.file_path == "App/Target.swift")
            .expect("the copy beside the caller")
            .id
            .clone();
        let found = ordinary.resolved().iter().find(|r| r.original.reference_name == "zz_high").expect("an ordinary answer");
        assert_eq!(found.target_node_id, beside_caller);
        assert_eq!(found.resolved_by, ResolvedBy::ExactMatch);
        assert_eq!(found.confidence, 0.8);
    }),
];
