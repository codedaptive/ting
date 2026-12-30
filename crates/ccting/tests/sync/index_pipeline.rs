// codechi:test rit
//! Indexing end to end: a multi-language cold build resolved into a store and read back, plus root-aware scan
//! configuration and explicit overrides across project builds, syncs and watcher scope.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ::source_files::{ScanConfig, PROJECT_CONFIG_FILENAME};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::store::Store;
use ::index::build_project_index;
use ::index::index_repo;
use ::index::sync_project_index;
use ::index::IndexOptions;
use ::index::NoSearchSink;
use ::index::ResolutionOutcome;

use crate::support::{git, temp_tree, write};

const MAPPER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<mapper namespace=\"com.acme.UserMapper\">\n  <select id=\"findUser\">select * from users</select>\n</mapper>\n";

/// Rust (a module root, two modules with a call across them, and one file recovered by the walker), Swift,
/// TypeScript, yaml, a MyBatis mapper, extracted ArkTS, and a .txt file mapped to unknown, which no extractor serves.
fn repository(root: &std::path::Path) {
    write(root, "src/greet.rs", "use crate::helper::helper;\npub fn greet() {\n    helper();\n}\n");
    write(root, "src/lib.rs", "mod greet;\nmod helper;\n");
    write(root, "src/helper.rs", "pub fn helper() {}\n");
    write(root, "src/broken.rs", "fn broken( {\n");
    write(
        root,
        "Sources/App/Model.swift",
        "class Model {\n    func load() {}\n}\n",
    );
    write(
        root,
        "web/app.ts",
        "export function render(): void {}\nexport class Widget {}\n",
    );
    write(root, "config/settings.yaml", "server:\n  port: 8080\n");
    write(root, "res/UserMapper.xml", MAPPER);
    write(
        root,
        "app/Index.ets",
        "@Entry\n@Component\nstruct Index {\n  build() {\n    Text('hello')\n  }\n}\n",
    );
    write(root, "notes/todo.txt", "Remember this.\n");
}

#[test]
fn rit_a_multi_language_repository_reads_back_through_the_store() {
    let tree = temp_tree("index-pipeline");
    let root = tree.root.join("repo");
    repository(&root);
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let options = IndexOptions {
        scan: Some(ScanConfig {
            overrides: HashMap::from([(".txt".to_string(), Language::Unknown)]),
            ..ScanConfig::default()
        }),
        threads: 3,
        indexed_at: Some(1_000),
        ..IndexOptions::default()
    };
    let never = AtomicBool::new(false);
    let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, Some(&never)).unwrap();

    assert!(result.success, "{result:?}");
    assert_eq!(result.files_discovered, 10);
    assert_eq!(
        (result.files_indexed, result.files_unsupported, result.files_errored),
        (9, 1, 0)
    );
    assert!(matches!(result.resolution, ResolutionOutcome::Ran(_)), "{:?}", result.resolution);
    let counts = store.counts().unwrap();
    assert_eq!(counts.files, 10);
    assert_eq!(
        (counts.nodes, counts.edges),
        (result.nodes_created, result.edges_created)
    );
    assert_eq!(counts.pending_references, 0, "resolved, or parked as failed");
    let greet = &store.nodes_by_name("greet").unwrap()[0];
    let helper = &store.nodes_by_name("helper").unwrap()[0];
    let calls = store.edges_out(&greet.id, &[EdgeKind::Calls]).unwrap();
    assert!(calls.iter().any(|e| e.target == helper.id), "the call across files: {calls:?}");

    let files = store.all_files().unwrap();
    let languages: Vec<(&str, Language)> = files.iter().map(|f| (f.path.as_str(), f.language)).collect();
    for expected in [
        ("src/greet.rs", Language::Rust),
        ("src/lib.rs", Language::Rust),
        ("Sources/App/Model.swift", Language::Swift),
        ("web/app.ts", Language::Typescript),
        ("config/settings.yaml", Language::Yaml),
        ("res/UserMapper.xml", Language::Xml),
        ("app/Index.ets", Language::Arkts),
        ("notes/todo.txt", Language::Unknown),
    ] {
        assert!(languages.contains(&expected), "{expected:?} in {languages:?}");
    }
    let record = |path: &str| store.file_by_path(path).unwrap().unwrap();
    let code = |path: &str| record(path).errors.unwrap()[0].code.clone();
    assert_eq!(code("notes/todo.txt").as_deref(), Some("no_extractor"));
    assert!(record("app/Index.ets").errors.is_none());
    assert_eq!(code("src/broken.rs").as_deref(), Some("parse_error"));
    // app/Index.ets gives 3 nodes: its file, the `Index` struct and its `build` method. Extract's golden
    // crates/extract/tests/extract/golden/arkts/entry__src__ohosTest__ets__testability__pages__Index.ets.json
    // shows the same shapes.
    assert_eq!(
        (
            record("src/broken.rs").node_count,
            record("app/Index.ets").node_count,
            record("notes/todo.txt").node_count,
        ),
        (1, 3, 0)
    );
    assert!(files.iter().all(|f| f.indexed_at == 1_000));

    let render = store.nodes_by_name("render").unwrap();
    assert_eq!(render.len(), 1);
    assert_eq!(
        (render[0].kind, render[0].language),
        (NodeKind::Function, Language::Typescript)
    );
    assert_eq!(store.nodes_by_name("Model").unwrap()[0].language, Language::Swift);
    let index = store.nodes_by_name("Index").unwrap();
    assert_eq!(index.len(), 1);
    assert_eq!((index[0].kind, index[0].language), (NodeKind::Struct, Language::Arkts));
    let build = store.nodes_by_name("build").unwrap();
    assert_eq!(build.len(), 1);
    assert_eq!((build[0].kind, build[0].language), (NodeKind::Method, Language::Arkts));
    assert!(!store.nodes_by_file("res/UserMapper.xml").unwrap().is_empty());
    let into_render = store.edges_in(&render[0].id, &[EdgeKind::Contains]).unwrap();
    assert_eq!(into_render.len(), 1);
    let file_node = store.node_by_id(&into_render[0].source).unwrap().unwrap();
    assert_eq!(
        (file_node.kind, file_node.file_path.as_str()),
        (NodeKind::File, "web/app.ts")
    );
    let out_of_file = store.edges_out(&file_node.id, &[EdgeKind::Contains]).unwrap();
    assert!(out_of_file.iter().any(|e| e.target == render[0].id));
}

/// Whether the index at `db` has a file record for `rel`.
fn indexed(db: &Path, rel: &str) -> bool {
    Store::open_reader(db).unwrap().file_by_path(rel).unwrap().is_some()
}

#[test]
fn rit_scan_config_build_follows_the_root_config_not_the_database_parent() {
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
}

#[test]
fn rit_scan_config_sync_removes_a_file_the_root_config_now_excludes() {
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
}

#[test]
fn rit_scan_config_explicit_settings_replace_the_root_config() {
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
}

#[test]
fn rit_scan_config_explicit_empty_settings_index_what_the_root_config_excludes() {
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
}

#[test]
fn rit_scan_config_explicit_settings_keep_the_other_build_options() {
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
}

#[test]
fn rit_scan_config_build_indexes_the_root_extension_mappings() {
    let tree = temp_tree("scan-config-extensions");
    let root = tree.root.join("repo");
    write(&root, "views/page.tmpl", "export function page(): void {}\n");
    write(&root, PROJECT_CONFIG_FILENAME, r#"{"extensions":{".tmpl":"typescript"}}"#);
    let db = tree.root.join("index.db");
    let result = build_project_index(&root, &db, &IndexOptions::default(), Duration::ZERO, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert!(indexed(&db, "views/page.tmpl"), "the root's extension mapping makes the file a source");
    assert!(!Store::open_reader(&db).unwrap().nodes_by_name("page").unwrap().is_empty());
}

#[test]
fn rit_scan_config_build_indexes_the_root_include_over_gitignore() {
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
}

#[test]
fn rit_scan_config_include_ignored_wires_embedded_repos_into_build_sync_and_watch_scope() {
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
}
