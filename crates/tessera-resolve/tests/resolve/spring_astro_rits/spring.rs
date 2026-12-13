use super::{
    assert_framework_edge, fixture::Indexed, CONFIG, CONFIG_FILE, CONTROLLER, CONTROLLER_FILE,
    GRADLE, VALUE_FILE, VALUE_SOURCE,
};
use ::shared_model::{EdgeKind, Language, NodeKind};

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_spring_index_persists_route_handler_and_key_without_config_value", || {
        let index = Indexed::new(
            "rit-spring-route",
            &[
                ("build.gradle", GRADLE),
                (CONTROLLER_FILE, CONTROLLER),
                (CONFIG_FILE, CONFIG),
            ],
        );
        let route = index.named(CONTROLLER_FILE, "GET /owners/{id}");
        assert_eq!(route.kind, NodeKind::Route);
        assert_eq!(
            route.id,
            "route:src/main/java/demo/OwnerController.java:5:GET:/owners/{id}"
        );
        assert_eq!(route.language, Language::Java);
        let handler = index.named(CONTROLLER_FILE, "show");
        assert_eq!(handler.kind, NodeKind::Method);
        assert_framework_edge(
            &index,
            &route,
            &handler,
            EdgeKind::References,
            "spring",
            0.95,
        );

        let key = index.named(CONFIG_FILE, "url");
        assert_eq!(key.kind, NodeKind::Constant);
        assert_eq!(key.qualified_name, "spring.datasource.url");
        // Inspect every serialized node field, not only the key's name or signature.
        let files = index.store.all_files().unwrap();
        assert!(files.iter().any(|file| file.path == CONFIG_FILE));
        for file in files {
            for node in index.store.nodes_by_file(&file.path).unwrap() {
                assert!(
                    !serde_json::to_string(&node)
                        .unwrap()
                        .contains("jdbc:secret"),
                    "a stored node leaks the config value: {node:?}"
                );
            }
        }
    }),
    ("rit_spring_index_value_binding_reaches_unique_config_key_at_point_nine", || {
        let index = Indexed::new(
            "rit-spring-value",
            &[
                ("build.gradle", GRADLE),
                (VALUE_FILE, VALUE_SOURCE),
                (CONFIG_FILE, CONFIG),
            ],
        );
        let binding = index.named(VALUE_FILE, "spring.datasource.url");
        assert_eq!(binding.kind, NodeKind::Constant);
        assert_eq!(
            binding.id,
            "spring-value:src/main/java/demo/DatabaseConfig.java:3:spring.datasource.url"
        );
        let key = index.named(CONFIG_FILE, "url");
        assert_eq!(key.qualified_name, "spring.datasource.url");
        assert_framework_edge(&index, &binding, &key, EdgeKind::References, "spring", 0.9);
    }),
    ("rit_spring_index_duplicate_value_key_reaches_profile_qualified_name_at_point_eight_five", || {
        let profile = "src/main/resources/application-dev.properties";
        let index = Indexed::new(
            "rit-spring-profile",
            &[
                ("build.gradle", GRADLE),
                (VALUE_FILE, VALUE_SOURCE),
                (CONFIG_FILE, CONFIG),
                (profile, "spring.datasource.url=jdbc:development\n"),
            ],
        );
        let binding = index.named(VALUE_FILE, "spring.datasource.url");
        assert_eq!(
            binding.id,
            "spring-value:src/main/java/demo/DatabaseConfig.java:3:spring.datasource.url"
        );
        let base_key = index.named(CONFIG_FILE, "url");
        let profile_key = index.named(profile, "url");
        assert_eq!(base_key.qualified_name, "spring.datasource.url");
        assert_eq!(profile_key.qualified_name, "spring.datasource.url");
        assert_ne!(
            base_key.id, profile_key.id,
            "both config candidates must exist"
        );
        assert_eq!(
            profile_key.id,
            "spring-config:src/main/resources/application-dev.properties:1:spring.datasource.url"
        );
        // The real cold index keeps the fork's higher ordinary match, not Spring's 0.75.
        let edges = index
            .store
            .edges_out(&binding.id, &[EdgeKind::References])
            .unwrap();
        assert_eq!(edges.len(), 1, "one binding reference: {edges:?}");
        assert_eq!(
            edges[0].target,
            "spring-config:src/main/resources/application-dev.properties:1:spring.datasource.url",
            "{edges:?}"
        );
        let metadata = edges[0].metadata.as_ref().expect("resolution metadata");
        assert_eq!(
            metadata.get("resolvedBy").and_then(|v| v.as_str()),
            Some("qualified-name")
        );
        assert_eq!(
            metadata.get("confidence").and_then(|v| v.as_f64()),
            Some(0.85)
        );
    }),
    ("rit_spring_index_kotlin_generic_handler_is_the_route_target", || {
        let file = "src/main/kotlin/demo/OwnerController.kt";
        let source = "package demo\n@RestController\n@RequestMapping(\"/owners\")\nclass OwnerController {\n    @GetMapping(\"/list\")\n    fun <T> list(): List<T> = emptyList()\n}\n";
        let index = Indexed::new(
            "rit-spring-kotlin",
            &[("build.gradle", GRADLE), (file, source)],
        );
        let route = index.named(file, "GET /owners/list");
        assert_eq!(route.kind, NodeKind::Route);
        assert_eq!(route.language, Language::Kotlin);
        assert_eq!(
            route.id,
            "route:src/main/kotlin/demo/OwnerController.kt:5:GET:/owners/list"
        );
        let handler = index.named(file, "list");
        assert!(
            matches!(handler.kind, NodeKind::Method | NodeKind::Function),
            "{handler:?}"
        );
        assert_eq!(handler.language, Language::Kotlin);
        assert_framework_edge(
            &index,
            &route,
            &handler,
            EdgeKind::References,
            "spring",
            0.95,
        );
    }),
];
