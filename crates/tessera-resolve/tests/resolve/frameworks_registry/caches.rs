use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_initialize_clears_the_framework_caches_before_it_detects", || {
        let log: Log = Arc::default();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(Fake::new("cached").logged(log.clone())));
        let ctx = MemoryContext::default();
        let mut resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
        log.lock().expect("the log").clear();
        resolver.initialize();
        assert_eq!(*log.lock().expect("the log"), ["clear", "detect"]);
    }),
    ("rit_clear_caches_keeps_the_detection_and_the_answers", || {
        let (ctx, target) = target_ctx();
        let log: Log = Arc::default();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("kept")
                .languages(&[Language::Swift])
                .claims("zz_kept")
                .answers("zz_kept", &target.id, 0.8)
                .logged(log.clone()),
        ));
        let mut resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
        log.lock().expect("the log").clear();
        resolver.clear_caches();
        assert!(!log.lock().expect("the log").iter().any(|e| e == "detect"));
        assert!(resolver.resolve_one(&swift_call("zz_kept")).is_some());
    }),
    ("rit_initialize_detects_again_for_the_languages_already_asked", || {
        let (ctx, target) = target_ctx();
        let flag = Arc::new(AtomicBool::new(false));
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("late")
                .languages(&[Language::Swift])
                .claims("zz_late")
                .answers("zz_late", &target.id, 0.8)
                .detects_when(flag.clone()),
        ));
        let mut resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
        let call = swift_call("zz_late");
        assert!(resolver.resolve_one(&call).is_none());
        flag.store(true, Ordering::SeqCst);
        resolver.initialize();
        assert!(resolver.resolve_one(&call).is_some());
    }),
];
