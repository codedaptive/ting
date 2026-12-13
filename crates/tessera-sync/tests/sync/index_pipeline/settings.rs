use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_scan_config_build_follows_the_root_config_not_the_database_parent", move || {
        let tree = temp_tree("scan-config-build");
        let root = tree.root.join("repo");
        write(&root, "src/a.rs", "pub fn a() {}\n");
        write(&root, "exported/x.rs", "pub fn x() {}\n");
        write(&root, PROJECT_CONFIG_FILENAME, r#"{"exclude":["exported/"]}"#);
        write(&tree.root, PROJECT_CONFIG_FILENAME, r#"{"exclude":["src/a.rs"]}"#);
        let db = tree.root.join("index.db");
        let result = build_project_index(&root, &db, &IndexOptions::default(), Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(result.success && result.warnings.is_empty(), "{result:?}");
        assert!(!indexed(&db, "exported/x.rs"), "the project root's exclude applies to the build");
        assert!(indexed(&db, "src/a.rs"), "the database parent's config is not the project's");
    });

    cases.check("rit_scan_config_sync_removes_a_file_the_root_config_now_excludes", move || {
        let tree = temp_tree("scan-config-sync");
        let root = tree.root.join("repo");
        write(&root, "src/a.rs", "pub fn a() {}\n");
        write(&root, "src/skip.rs", "pub fn skip() {}\n");
        let db = tree.root.join("index.db");
        build_project_index(&root, &db, &IndexOptions::default(), Duration::ZERO, &mut |_| {}, None).unwrap();
        write(&root, PROJECT_CONFIG_FILENAME, r#"{"exclude":["src/skip.rs"]}"#);
        write(&tree.root, PROJECT_CONFIG_FILENAME, r#"{"exclude":["src/a.rs"]}"#);
        let result = sync_project_index(&root, &db, &IndexOptions::default(), Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(result.success && result.warnings.is_empty(), "{result:?}");
        assert_eq!(result.removed, ["src/skip.rs"], "{result:?}");
        assert!(!indexed(&db, "src/skip.rs"));
        assert!(indexed(&db, "src/a.rs"));
    });

    cases.check("rit_scan_config_explicit_settings_replace_the_root_config", move || {
        let tree = temp_tree("scan-config-explicit");
        let root = tree.root.join("repo");
        write(&root, "src/a.rs", "pub fn a() {}\n");
        write(&root, "src/b.rs", "pub fn b() {}\n");
        write(&root, PROJECT_CONFIG_FILENAME, r#"{"exclude":["src/a.rs"]}"#);
        let db = tree.root.join("index.db");
        let options = IndexOptions {
            scan: Some(ScanConfig {
                exclude: vec!["src/b.rs".into()],
                ..ScanConfig::default()
            }),
            ..IndexOptions::default()
        };
        build_project_index(&root, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(indexed(&db, "src/a.rs"), "the caller's settings replace the root's exclude");
        assert!(!indexed(&db, "src/b.rs"));
    });

    cases.check("rit_scan_config_explicit_empty_settings_index_what_the_root_config_excludes", move || {
        let tree = temp_tree("scan-config-explicit-empty");
        let root = tree.root.join("repo");
        write(&root, "src/a.rs", "pub fn a() {}\n");
        write(&root, PROJECT_CONFIG_FILENAME, r#"{"exclude":["src/a.rs"]}"#);
        let db = tree.root.join("index.db");
        let options = IndexOptions {
            scan: Some(ScanConfig::default()),
            ..IndexOptions::default()
        };
        build_project_index(&root, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(indexed(&db, "src/a.rs"), "an explicit empty scan is the caller's choice, not a request for the root's");
    });

    cases.check("rit_scan_config_explicit_settings_keep_the_other_build_options", move || {
        let tree = temp_tree("scan-config-options");
        let root = tree.root.join("repo");
        write(&root, "src/a.rs", "pub fn a() {}\n");
        write(&root, "src/b.rs", "pub fn b() {}\n");
        write(&root, PROJECT_CONFIG_FILENAME, r#"{"exclude":["src/b.rs"]}"#);
        let db = tree.root.join("index.db");
        let options = IndexOptions {
            scan: Some(ScanConfig {
                exclude: vec!["src/a.rs".into()],
                ..ScanConfig::default()
            }),
            threads: 1,
            files_per_batch: 2,
            resolve: false,
            indexed_at: Some(77),
            ..IndexOptions::default()
        };
        let result = build_project_index(&root, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(result.success && result.warnings.is_empty(), "{result:?}");
        assert!(matches!(result.resolution, ResolutionOutcome::NotRun { .. }), "{:?}", result.resolution);
        assert_eq!(result.files_indexed, 1);
        assert!(indexed(&db, "src/b.rs"), "the explicit exclude replaces the root's");
        assert_eq!(Store::open_reader(&db).unwrap().file_by_path("src/b.rs").unwrap().unwrap().indexed_at, 77);
    });
}
