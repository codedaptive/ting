use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_rust_use_rename_is_answered_by_the_scope_not_by_a_framework", || {
        let decoy = hand_node(NodeKind::Function, "page", "page", "src/decoy.rs", Language::Rust, 1);
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("decoy")
                .languages(&[Language::Rust])
                .claims("page")
                .answers("page", &decoy.id, 0.95),
        ));
        let built = Project::new()
            .src("src/handlers.rs", "pub fn render() {}\n")
            .src("src/main.rs", "use crate::handlers::render as page;\nfn main() { page(); }\n")
            .node(decoy)
            .build_with(registry);
        assert_eq!(built.targets("main", EdgeKind::Calls), ["src/handlers.rs:render"]);
    }),
    ("rit_a_rust_local_binding_gives_no_answer_even_when_a_framework_would", || {
        let decoy = hand_node(NodeKind::Function, "render", "render", "src/decoy.rs", Language::Rust, 1);
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("decoy")
                .languages(&[Language::Rust])
                .claims("render")
                .answers("render", &decoy.id, 0.95),
        ));
        let built = Project::new()
            .src("src/main.rs", "fn main() { let render = 1; render(); }\n")
            .node(decoy)
            .build_with(registry);
        assert!(built.targets("main", EdgeKind::Calls).is_empty());
    }),
    ("rit_a_framework_extraction_node_joins_the_project_graph", || {
        let route = hand_node(NodeKind::Route, "GET /x", "x::route:/x", "App/A.swift", Language::Swift, 1);
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("extractor").languages(&[Language::Swift]).extracts(route),
        ));
        let built = Project::new()
            .src("App/A.swift", "func a() {}\n")
            .build_with(registry);
        let names: Vec<&str> = built.routes().iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["GET /x"]);
    }),
    ("rit_a_qualified_swift_supertype_is_the_type_its_path_names_before_any_framework_is_asked", || {
        // Fork index.ts 1845–1857: a qualified Swift inheritance entry returns the type its path names, before the pre-filter
        // and before the framework strategy. The framework's own answer, at 0.95, is a decoy that must not be taken.
        let decoy = hand_node(NodeKind::Protocol, "zz_qual_decoy", "zz_qual_decoy", "App/Decoy.swift", Language::Swift, 1);
        let log: Log = Default::default();
        let mut ctx = MemoryContext::default();
        read_file(&mut ctx, "App/Kit.swift", KIT, Language::Swift);
        let uses = read_file(&mut ctx, "App/Uses.swift", "class QC: Kit.Runner {}\n", Language::Swift);
        ctx.add_node(decoy.clone());
        let supertype = dotted_supertype(&uses, "Kit.Runner", &ctx);
        let resolver = ReferenceResolver::new(&ctx).with_frameworks(claimer(
            Language::Swift,
            "Kit.Runner",
            &decoy.id,
            0.95,
            log.clone(),
        ));
        let answer = resolver.resolve_one(&supertype).expect("the qualified entry's answer");
        let runner = ctx.get_nodes_by_name("Runner").first().expect("the nested protocol").id.clone();
        assert_eq!(answer.target_node_id, runner);
        assert_ne!(answer.resolved_by, ResolvedBy::Framework);
        let asked = log.lock().expect("the log").clone();
        assert!(asked.iter().all(|c| c != "resolve:Kit.Runner"), "{asked:?}");
    }),
    ("rit_a_qualified_swift_supertype_whose_path_names_no_type_is_no_answer_and_no_framework_is_asked", || {
        // The same early return: `Missing` names no type, so the entry is no answer, and a framework that claims and answers
        // `Missing.Runner` is never asked (the log is the proof, not a count of answers). The indexed `Runner` is the namesake
        // a last-segment match would take, so the absence is the qualifier's doing.
        let decoy = hand_node(NodeKind::Protocol, "zz_miss_decoy", "zz_miss_decoy", "App/Decoy.swift", Language::Swift, 1);
        let log: Log = Default::default();
        let mut ctx = MemoryContext::default();
        read_file(&mut ctx, "App/Kit.swift", KIT, Language::Swift);
        let uses = read_file(&mut ctx, "App/Uses.swift", "class QC: Missing.Runner {}\n", Language::Swift);
        ctx.add_node(decoy.clone());
        assert!(!ctx.get_nodes_by_name("Runner").is_empty(), "the namesake is indexed");
        let supertype = dotted_supertype(&uses, "Missing.Runner", &ctx);
        let resolver = ReferenceResolver::new(&ctx).with_frameworks(claimer(
            Language::Swift,
            "Missing.Runner",
            &decoy.id,
            0.95,
            log.clone(),
        ));
        assert!(resolver.resolve_one(&supertype).is_none());
        let asked = log.lock().expect("the log").clone();
        assert!(asked.iter().all(|c| c != "resolve:Missing.Runner"), "{asked:?}");
    }),
    ("rit_a_framework_answer_to_a_nested_swift_type_is_dropped_outside_its_owner_and_kept_inside_it", || {
        // swift type visibility: a nested type is named bare only from inside its owner. The caller in another file asks the
        // framework (the log), and the framework's answer for it is dropped.
        let probe = Project::new().src("App/Outer.swift", OUTER).build();
        let inner = probe.named("Inner").first().expect("the nested type").id.clone();
        let outside_log: Log = Default::default();
        let outside = Project::new()
            .src("App/Outer.swift", OUTER)
            .src("App/Caller.swift", "func caller() { Inner() }\n")
            .build_with(claimer(Language::Swift, "Inner", &inner, 0.8, outside_log.clone()));
        assert!(outside.resolved().iter().all(|r| r.original.file_path != "App/Caller.swift"));
        let asked = outside_log.lock().expect("the log").clone();
        assert!(asked.iter().any(|c| c == "resolve:Inner"), "{asked:?}");
        let inside = Project::new()
            .src("App/Outer.swift", OUTER)
            .build_with(claimer(Language::Swift, "Inner", &inner, 0.8, Default::default()));
        assert!(inside
            .resolved()
            .iter()
            .any(|r| r.original.file_path == "App/Outer.swift" && r.original.reference_name == "Inner" && r.target_node_id == inner));
    }),
];
