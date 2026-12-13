use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_get_returns_the_named_resolver_or_nothing", || {
        let registry = FrameworkRegistry::default();
        assert_eq!(
            registry.get("vapor").map(|f| f.name().to_string()),
            Some("vapor".into())
        );
        assert!(registry.get("react").is_none());
    }),
    ("rit_detect_keeps_the_frameworks_that_detect_in_registry_order", || {
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(Fake::new("first-yes")));
        registry.register(Arc::new(Fake::new("middle-no").detects(Ok(false))));
        registry.register(Arc::new(Fake::new("last-yes")));
        let found = registry.detect(&MemoryContext::default());
        assert_eq!(names_of(&found), ["first-yes", "last-yes"]);
    }),
    ("rit_detection_reads_the_context_it_is_given", || {
        let mut swift_project = MemoryContext::default();
        swift_project.add_file("App/Home.swift", "import SwiftUI\n");
        let registry = FrameworkRegistry::default();
        assert!(names_of(&registry.detect(&swift_project)).contains(&"swiftui".to_string()));
        assert!(!names_of(&registry.detect(&MemoryContext::default())).contains(&"swiftui".to_string()));
    }),
    ("rit_applicable_keeps_a_framework_that_lists_no_language_but_not_one_that_lists_none", || {
        let found = applicable_frameworks(
            &list(vec![Fake::new("universal"), Fake::new("empty").languages(&[])]),
            Language::Swift,
        );
        assert_eq!(names_of(&found), ["universal"]);
    }),
    ("rit_resolving_reads_resolve_languages_before_languages", || {
        let items = || {
            list(vec![Fake::new("split")
                .languages(&[Language::Swift])
                .resolve_languages(&[Language::Rust])])
        };
        assert!(resolving_frameworks(&items(), Language::Swift).is_empty());
        assert_eq!(names_of(&resolving_frameworks(&items(), Language::Rust)), ["split"]);
    }),
    ("rit_resolving_falls_back_to_languages_when_resolve_languages_is_absent", || {
        let items = list(vec![Fake::new("plain").languages(&[Language::Swift])]);
        assert_eq!(names_of(&resolving_frameworks(&items, Language::Swift)), ["plain"]);
        assert!(resolving_frameworks(&items, Language::Rust).is_empty());
    }),
    ("rit_extraction_runs_only_for_languages_listed_in_languages", || {
        let decoy = hand_node(NodeKind::Route, "GET /x", "x", "App/A.swift", Language::Swift, 1);
        let items = list(vec![Fake::new("split")
            .languages(&[Language::Rust])
            .resolve_languages(&[Language::Swift])
            .extracts(decoy)]);
        let found = extract_frameworks("App/A.swift", "", Language::Swift, &items);
        assert!(found.nodes.is_empty());
    }),
    ("rit_extraction_concatenates_the_applicable_frameworks_in_detected_order", || {
        let items = list(vec![
            Fake::new("first").languages(&[Language::Swift]).extracts(hand_node(
                NodeKind::Route,
                "first-node",
                "a",
                "App/A.swift",
                Language::Swift,
                1,
            )),
            Fake::new("second").languages(&[Language::Swift]).extracts(hand_node(
                NodeKind::Route,
                "second-node",
                "b",
                "App/A.swift",
                Language::Swift,
                2,
            )),
        ]);
        let found = extract_frameworks("App/A.swift", "", Language::Swift, &items);
        let names: Vec<&str> = found.nodes.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(names, ["first-node", "second-node"]);
    }),
    ("rit_a_framework_with_no_extraction_adds_no_nodes_or_references", || {
        let items = list(vec![Fake::new("silent").languages(&[Language::Swift])]);
        let found = extract_frameworks("App/A.swift", "", Language::Swift, &items);
        assert!(found.nodes.is_empty());
        assert!(found.references.is_empty());
    }),
];
