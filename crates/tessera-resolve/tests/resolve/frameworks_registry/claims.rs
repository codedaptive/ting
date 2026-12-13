use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_framework_that_owns_a_reference_stops_the_ordinary_match_even_when_it_finds_nothing", || {
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(Fake::new("owner").languages(&[Language::Swift]).claims("zz_owned").owns()));
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_owned() }\n")
            .src("App/Other.swift", "func zz_owned() {}\n")
            .build_with(registry);
        assert!(built.targets("caller", EdgeKind::Calls).is_empty());
    }),
    ("rit_an_owning_framework_answers_with_the_best_of_the_candidates", || {
        let (_, target) = target_ctx();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("owner")
                .languages(&[Language::Swift])
                .claims("zz_both")
                .owns()
                .answers("zz_both", &target.id, 0.6),
        ));
        registry.register(Arc::new(
            Fake::new("better")
                .languages(&[Language::Swift])
                .claims("zz_both")
                .answers("zz_both", &target.id, 0.7),
        ));
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_both() }\n")
            .node(target)
            .build_with(registry);
        let answer = built.resolved().iter().find(|r| r.original.reference_name == "zz_both").expect("an answer");
        assert_eq!(answer.metadata.as_ref().and_then(|m| m.get("framework")).and_then(|v| v.as_str()), Some("better"));
        assert_eq!(answer.confidence, 0.7);
    }),
    ("rit_a_claimed_name_the_index_lacks_reaches_the_framework_for_its_language", || {
        let (_, target) = target_ctx();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("swift-only")
                .languages(&[Language::Swift])
                .claims("zz_claimed")
                .answers("zz_claimed", &target.id, 0.8),
        ));
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_claimed() }\n")
            .node(target)
            .build_with(registry);
        assert_eq!(built.targets("caller", EdgeKind::Calls), ["App/Target.swift:zz_target"]);
    }),
    ("rit_a_claim_does_not_admit_the_name_for_another_language", || {
        let (_, target) = target_ctx();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("swift-only")
                .languages(&[Language::Swift])
                .claims("zz_claimed")
                .answers("zz_claimed", &target.id, 0.8),
        ));
        let built = Project::new()
            .src("src/main.rs", "fn caller() { zz_claimed(); }\n")
            .node(target)
            .build_with(registry);
        assert!(built.resolved().is_empty());
    }),
    ("rit_a_function_value_reference_is_never_answered_by_a_framework", || {
        // Fork index.ts 1765–1789: a `function_ref` returns from its own branch (import, then `matchFunctionRef`) and "never
        // reach[es] the framework or fuzzy strategies". The fake would answer with the decoy at 0.95 if it were asked.
        let decoy = hand_node(NodeKind::Function, "zz_fn_decoy", "zz_fn_decoy", "App/Decoy.swift", Language::Swift, 1);
        let real = hand_node(NodeKind::Function, "zz_fn", "zz_fn", "App/Real.swift", Language::Swift, 1);
        let real_id = real.id.clone();
        let mut ctx = MemoryContext::default();
        ctx.add_file("App/Real.swift", "func zz_fn() {}\n");
        ctx.add_node(real);
        ctx.add_node(decoy.clone());
        let log: Log = Default::default();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("claimer")
                .languages(&[Language::Swift])
                .claims("zz_fn")
                .answers("zz_fn", &decoy.id, 0.95)
                .logged(log.clone()),
        ));
        let value = reference(
            "fn:App/Caller.swift:caller:1",
            "zz_fn",
            ReferenceKind::FunctionRef,
            Language::Swift,
            "App/Caller.swift",
            1,
        );
        let resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
        let answer = resolver.resolve_one(&value).map(|r| r.target_node_id);
        assert_eq!(answer, Some(real_id));
        let asked = log.lock().expect("the log").clone();
        assert!(asked.iter().all(|c| !c.starts_with("resolve:")), "the framework was asked: {asked:?}");
    }),
    ("rit_a_framework_call_answer_may_cross_into_another_code_family", || {
        let rust_target = hand_node(NodeKind::Function, "zz_rust", "zz_rust", "src/lib.rs", Language::Rust, 1);
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("bridge-like")
                .languages(&[Language::Swift])
                .claims("zz_into_rust")
                .answers("zz_into_rust", &rust_target.id, 0.8),
        ));
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_into_rust() }\n")
            .node(rust_target)
            .build_with(registry);
        assert_eq!(built.targets("caller", EdgeKind::Calls), ["src/lib.rs:zz_rust"]);
    }),
];
