use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_scan_config_build_indexes_the_root_extension_mappings", move || {
        let tree = temp_tree("scan-config-extensions");
        let root = tree.root.join("repo");
        write(&root, "views/page.tmpl", "export function page(): void {}\n");
        write(&root, PROJECT_CONFIG_FILENAME, r#"{"extensions":{".tmpl":"typescript"}}"#);
        let db = tree.root.join("index.db");
        let result = build_project_index(&root, &db, &IndexOptions::default(), Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert!(indexed(&db, "views/page.tmpl"), "the root's extension mapping makes the file a source");
        assert!(!Store::open_reader(&db).unwrap().nodes_by_name("page").unwrap().is_empty());
    });

    cases.check("rit_scan_config_build_indexes_the_root_include_over_gitignore", move || {
        let tree = temp_tree("scan-config-include");
        let root = tree.root.join("repo");
        write(&root, ".gitignore", "gen/\n");
        write(&root, "src/a.rs", "pub fn a() {}\n");
        write(&root, "gen/b.rs", "pub fn b() {}\n");
        write(&root, PROJECT_CONFIG_FILENAME, r#"{"include":["gen/"]}"#);
        let db = tree.root.join("index.db");
        let result = build_project_index(&root, &db, &IndexOptions::default(), Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert!(indexed(&db, "gen/b.rs"), "the root's include brings the gitignored folder in");
    });

    cases.check("rit_scan_config_include_ignored_wires_embedded_repos_into_build_sync_and_watch_scope", move || {
        let tree = temp_tree("scan-config-include-ignored");
        let root = tree.root.join("repo");
        let embedded = root.join("packages/lib");
        write(&embedded, "lib.ts", "export function lib(): void {}\n");
        git(&embedded, &["init", "-q"]);
        git(&embedded, &["add", "-A"]);
        git(&embedded, &["commit", "-qm", "embedded"]);
        write(&root, ".gitignore", "/packages/\n");
        write(&root, "app.ts", "export function app(): void {}\n");
        git(&root, &["init", "-q"]);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "project"]);
        write(&root, PROJECT_CONFIG_FILENAME, r#"{"includeIgnored":["packages/"]}"#);
        let zero_db = tree.root.join("zero.db");
        let zero = IndexOptions { scan: Some(ScanConfig::default()), ..IndexOptions::default() };
        build_project_index(&root, &zero_db, &zero, Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(!indexed(&zero_db, "packages/lib/lib.ts"), "the ignored embedded repo needs the opt-in");
        let db = tree.root.join("index.db");
        let built = build_project_index(&root, &db, &IndexOptions::default(), Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(built.success, "{built:?}");
        assert!(indexed(&db, "packages/lib/lib.ts"), "includeIgnored reaches embedded discovery");
        let (watch, _) = crate::support::watch(&root, Duration::from_millis(50));
        assert!(!watch.scope().unwrap().ignores("packages/lib/lib.ts"));
        write(&embedded, "new.ts", "export function added(): void {}\n");
        let synced = sync_project_index(&root, &db, &IndexOptions::default(), Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(synced.success, "{synced:?}");
        assert!(synced.added.contains(&"packages/lib/new.ts".to_string()));
        assert!(!Store::open_reader(&db).unwrap().nodes_by_name("added").unwrap().is_empty());
    });
}
