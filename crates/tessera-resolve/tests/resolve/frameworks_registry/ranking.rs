use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_first_framework_at_or_above_point_nine_answers_at_once", || {
        // The fork's 0.9 cutoff treats a high-confidence framework answer as sufficient to stop searching. The log shows
        // that the later framework, which would answer higher (0.95), is never asked.
        let (_, target) = target_ctx();
        let first_log: Log = Default::default();
        let higher_log: Log = Default::default();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("first")
                .languages(&[Language::Swift])
                .claims("zz_pick")
                .answers("zz_pick", &target.id, 0.9)
                .logged(first_log.clone()),
        ));
        registry.register(Arc::new(
            Fake::new("higher")
                .languages(&[Language::Swift])
                .claims("zz_pick")
                .answers("zz_pick", &target.id, 0.95)
                .logged(higher_log.clone()),
        ));
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_pick() }\n")
            .node(target)
            .build_with(registry);
        let answer = built
            .resolved()
            .iter()
            .find(|r| r.original.reference_name == "zz_pick")
            .expect("an answer");
        assert_eq!(answer.resolved_by, ResolvedBy::Framework);
        assert_eq!(answer.confidence, 0.9);
        assert_eq!(answer.metadata.as_ref().and_then(|m| m.get("framework")).and_then(|v| v.as_str()), Some("first"));
        let asked_first = first_log.lock().expect("the first log").clone();
        let asked_higher = higher_log.lock().expect("the higher log").clone();
        assert!(asked_first.iter().any(|c| c == "resolve:zz_pick"), "{asked_first:?}");
        assert!(
            asked_higher.iter().all(|c| !c.starts_with("resolve:")),
            "the later framework was asked to resolve: {asked_higher:?}"
        );
    }),
    ("rit_lower_candidates_keep_the_discovery_order_on_a_tie", || {
        let (_, target) = target_ctx();
        let mut registry = FrameworkRegistry::default();
        for name in ["low-a", "low-b"] {
            registry.register(Arc::new(
                Fake::new(name)
                    .languages(&[Language::Swift])
                    .claims("zz_tie")
                    .answers("zz_tie", &target.id, 0.7),
            ));
        }
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_tie() }\n")
            .node(target)
            .build_with(registry);
        let answer = built.resolved().iter().find(|r| r.original.reference_name == "zz_tie").expect("an answer");
        assert_eq!(answer.metadata.as_ref().and_then(|m| m.get("framework")).and_then(|v| v.as_str()), Some("low-a"));
    }),
    ("rit_a_strictly_higher_lower_candidate_replaces_the_earlier_one", || {
        let (_, target) = target_ctx();
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("low-a")
                .languages(&[Language::Swift])
                .claims("zz_tie")
                .answers("zz_tie", &target.id, 0.7),
        ));
        registry.register(Arc::new(
            Fake::new("low-b")
                .languages(&[Language::Swift])
                .claims("zz_tie")
                .answers("zz_tie", &target.id, 0.75),
        ));
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_tie() }\n")
            .node(target)
            .build_with(registry);
        let answer = built.resolved().iter().find(|r| r.original.reference_name == "zz_tie").expect("an answer");
        assert_eq!(answer.metadata.as_ref().and_then(|m| m.get("framework")).and_then(|v| v.as_str()), Some("low-b"));
        assert_eq!(answer.confidence, 0.75);
    }),
    ("rit_an_import_answer_at_point_nine_is_not_displaced_by_a_lower_framework", || {
        let mut registry = FrameworkRegistry::default();
        let decoy = hand_node(NodeKind::Function, "zz_imp", "zz_imp", "App/Decoy.ts", Language::Typescript, 1);
        registry.register(Arc::new(
            Fake::new("typed")
                .languages(&[Language::Typescript])
                .claims("zz_imp")
                .answers("zz_imp", &decoy.id, 0.6),
        ));
        let built = Project::new()
            .src("lib/a.ts", "export function zz_imp() {}\n")
            .src("app/b.ts", "import { zz_imp } from '../lib/a';\nfunction use() { zz_imp(); }\n")
            .node(decoy)
            .with_imports()
            .build_with(registry);
        assert_eq!(
            built.targets("use", EdgeKind::Calls),
            ["lib/a.ts:zz_imp"]
        );
    }),
];
