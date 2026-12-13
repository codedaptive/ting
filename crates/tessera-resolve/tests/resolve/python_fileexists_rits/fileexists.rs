//! Fileexists cases: StoreContext's indexed-first/directory probes and out-of-root extends.
//! store_context_resolution::rit_a_second_call_is_a_memo_hit_and_reads_nothing pins
//! the disk:is_file profile key and its zero count.

use super::indexed;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_path::resolve_import_path;
use ::resolve_base::path_aliases::load_project_aliases;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::TempStore;
use ::shared_model::Language;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_resolve_fileexists_import_resolves_directory_without_an_index_file", || {
        let (repo, store) = indexed(
            "fileexists-directory",
            &[
                ("src/main.ts", "import './utils';\n"),
                ("src/utils/.keep", ""),
            ],
        );
        assert!(store.file_by_path("src/main.ts").unwrap().is_some());
        assert!(repo.root().join("src/utils").is_dir());
        assert!(!repo.root().join("src/utils/index.ts").exists());
        let ctx = StoreContext::new(&store, repo.root().to_path_buf());
        assert!(!ctx.is_indexed_file("src/utils"));
        assert_eq!(
            resolve_import_path(
                "./utils",
                "src/main.ts",
                Language::Typescript,
                &ctx,
                &ProjectConfig::default()
            )
            .as_deref(),
            Some("src/utils")
        );
        assert!(ctx.take_error().is_none());
    }),
    ("rit_resolve_fileexists_deleted_indexed_file_still_resolves_from_known_files", || {
        let (repo, store) = indexed(
            "fileexists-deleted",
            &[
                ("src/main.ts", "import './gone';\n"),
                ("src/gone.ts", "export const gone = 1;\n"),
            ],
        );
        assert!(store.file_by_path("src/gone.ts").unwrap().is_some());
        std::fs::remove_file(repo.root().join("src/gone.ts")).unwrap();
        assert!(!repo.root().join("src/gone.ts").exists());
        let ctx = StoreContext::new(&store, repo.root().to_path_buf());
        assert!(ctx.get_all_files().iter().any(|p| p == "src/gone.ts"));
        assert_eq!(
            resolve_import_path(
                "./gone",
                "src/main.ts",
                Language::Typescript,
                &ctx,
                &ProjectConfig::default()
            )
            .as_deref(),
            Some("src/gone.ts")
        );
        assert!(ctx.take_error().is_none());
    }),
    ("rit_resolve_fileexists_absolute_extends_outside_root_inherits_paths", || {
        let t = TempStore::new("rit-fileexists-absolute");
        t.write(
            "../base.json",
            r#"{"compilerOptions":{"paths":{"@base/*":["lib/*"]}}}"#,
        );
        let base = t.root().parent().unwrap().join("base.json");
        assert!(base.is_absolute());
        t.write(
            "tsconfig.json",
            &serde_json::json!({"extends": base}).to_string(),
        );
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(
            !ctx.file_exists("../base.json"),
            "the import probe remains root-confined"
        );
        let aliases = load_project_aliases(&ctx, "").expect("absolute outside-root extends");
        assert_eq!(aliases.base_url, "..");
        assert_eq!(aliases.patterns.len(), 1);
        assert_eq!(aliases.patterns[0].prefix, "@base/");
        assert_eq!(aliases.patterns[0].replacements, ["lib/*"]);
        assert!(aliases.patterns[0].has_wildcard);
        assert!(ctx.take_error().is_none());
    }),
    ("rit_resolve_fileexists_package_extends_walks_node_modules_above_project_root", || {
        let t = TempStore::new("rit-fileexists-package");
        t.write("tsconfig.json", r#"{"extends":"@config/base"}"#);
        t.write(
            "../node_modules/@config/base/tsconfig.json",
            r#"{"compilerOptions":{"paths":{"@pkg/*":["src/*"]}}}"#,
        );
        assert!(!t.root().join("node_modules").exists());
        let ctx = StoreContext::new(&t.store, t.root());
        let aliases = load_project_aliases(&ctx, "").expect("package config above project root");
        assert_eq!(aliases.base_url, "../node_modules/@config/base");
        assert_eq!(aliases.patterns.len(), 1);
        assert_eq!(aliases.patterns[0].prefix, "@pkg/");
        assert_eq!(aliases.patterns[0].replacements, ["src/*"]);
        assert!(aliases.patterns[0].has_wildcard);
        assert!(ctx.take_error().is_none());
    }),
];
