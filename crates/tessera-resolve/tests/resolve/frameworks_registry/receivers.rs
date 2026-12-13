use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_rust_receiver_typed_to_a_std_wrapper_is_answered_none_and_the_framework_still_answers", || {
        // Answer(None): the exclusive Rust decision reads `shared: Rc<Widget>` and finds `clone` std-owned on that wrapper
        // (rust_typed_method_call, `Some(None)`), so match_reference answers None (match_reference.rs 81–83). The witness is
        // MODELLED: a node whose qualified name is `shared.clone`, not a parsed declaration. The public qualified matcher
        // selects it on its own, so the None is the Rust authority's. The framework's 0.8 is applicable and logged, and it
        // wins: the later ordinary authority does not erase the earlier framework answer.
        let mut ctx = MemoryContext::default();
        read_file(&mut ctx, "src/main.rs", RC_CLONE, Language::Rust);
        let caller = id_named(&ctx, "caller");
        let witness = hand_node(NodeKind::Method, "clone", "shared.clone", "src/main.rs", Language::Rust, 4);
        let decoy = hand_node(NodeKind::Function, "zz_clone_decoy", "zz_clone_decoy", "src/decoy.rs", Language::Rust, 1);
        ctx.add_node(witness.clone());
        ctx.add_node(decoy.clone());
        let call = reference(&caller, "shared.clone", ReferenceKind::Edge(EdgeKind::Calls), Language::Rust, "src/main.rs", 4);
        let (swift, rust) = (SwiftMemo::default(), RustMemo::default());
        let witnessed = match_by_qualified_name(&call, &ctx, &GoMemo::default()).expect("the modelled witness");
        assert_eq!(witnessed.target_node_id, witness.id);
        assert!(match_reference(&call, &ctx, &swift, &rust, &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new()).is_none());
        let log: Log = Default::default();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("typed-claim")
                .languages(&[Language::Rust])
                .claims("shared.clone")
                .answers("shared.clone", &decoy.id, 0.8)
                .logged(log.clone()),
        ));
        let answer = ReferenceResolver::new(&ctx)
            .with_frameworks(registry)
            .resolve_one(&call)
            .expect("the framework answer");
        assert_eq!(answer.target_node_id, decoy.id);
        assert_eq!(answer.resolved_by, ResolvedBy::Framework);
        assert_eq!(answer.confidence, 0.8);
        let asked = log.lock().expect("the log").clone();
        assert!(asked.iter().any(|c| c == "resolve:shared.clone"), "{asked:?}");
    }),
    ("rit_a_rust_receiver_whose_binding_type_is_unread_leaves_the_shared_witness_to_the_driver_order", || {
        // Unread: `shared` is bound by `let shared = make_shared();`, and no file declares `make_shared`, so the binding's type
        // cannot be read and its line is kept as evidence (RustCallResult::Unread, match_reference.rs 84). The shared name
        // strategy then picks the one method `tally` at 0.7, which public matching selects. That beats the applicable
        // framework's lower 0.6: the driver keeps the higher ordinary candidate.
        let mut ctx = MemoryContext::default();
        read_file(&mut ctx, "src/main.rs", TALLY_UNREAD, Language::Rust);
        let caller = id_named(&ctx, "caller");
        let tally = id_named(&ctx, "tally");
        let decoy = hand_node(NodeKind::Function, "zz_low_tally", "zz_low_tally", "src/decoy.rs", Language::Rust, 1);
        ctx.add_node(decoy.clone());
        let call = reference(&caller, "shared.tally", ReferenceKind::Edge(EdgeKind::Calls), Language::Rust, "src/main.rs", 7);
        let public = match_reference(&call, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
            .expect("the shared witness");
        assert_eq!(public.target_node_id, tally);
        assert_eq!(public.confidence, 0.7);
        let log: Log = Default::default();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("lower-claim")
                .languages(&[Language::Rust])
                .claims("shared.tally")
                .answers("shared.tally", &decoy.id, 0.6)
                .logged(log.clone()),
        ));
        let answer = ReferenceResolver::new(&ctx)
            .with_frameworks(registry)
            .resolve_one(&call)
            .expect("an answer");
        assert_eq!(answer.target_node_id, tally);
        assert_ne!(answer.resolved_by, ResolvedBy::Framework);
        assert_eq!(answer.confidence, 0.7);
        let asked = log.lock().expect("the log").clone();
        assert!(asked.iter().any(|c| c == "resolve:shared.tally"), "{asked:?}");
    }),
    ("rit_a_rust_receiver_with_no_binding_ties_the_shared_witness_and_the_framework_keeps_the_tie", || {
        // NotApplicable: no `let` binds `shared`, so the exclusive reader has no binding to read (RustCallResult::NotApplicable,
        // match_reference.rs 85). The same shared witness `tally` answers at 0.7, and the applicable framework answers at
        // the same 0.7. The framework is the first candidate, and higher_confidence keeps the first of equal confidences.
        let mut ctx = MemoryContext::default();
        read_file(&mut ctx, "src/main.rs", TALLY_UNBOUND, Language::Rust);
        let caller = id_named(&ctx, "caller");
        let tally = id_named(&ctx, "tally");
        let decoy = hand_node(NodeKind::Function, "zz_tie_tally", "zz_tie_tally", "src/decoy.rs", Language::Rust, 1);
        ctx.add_node(decoy.clone());
        let call = reference(&caller, "shared.tally", ReferenceKind::Edge(EdgeKind::Calls), Language::Rust, "src/main.rs", 6);
        let public = match_reference(&call, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
            .expect("the shared witness");
        assert_eq!(public.target_node_id, tally);
        assert_eq!(public.confidence, 0.7);
        let log: Log = Default::default();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("tie-claim")
                .languages(&[Language::Rust])
                .claims("shared.tally")
                .answers("shared.tally", &decoy.id, 0.7)
                .logged(log.clone()),
        ));
        let answer = ReferenceResolver::new(&ctx)
            .with_frameworks(registry)
            .resolve_one(&call)
            .expect("an answer");
        assert_eq!(answer.target_node_id, decoy.id);
        assert_eq!(answer.resolved_by, ResolvedBy::Framework);
        assert_eq!(answer.confidence, 0.7);
        let asked = log.lock().expect("the log").clone();
        assert!(asked.iter().any(|c| c == "resolve:shared.tally"), "{asked:?}");
    }),
];
