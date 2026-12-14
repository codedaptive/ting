//! Groups 8-11: root-relative disk reads, lexical guards, unguarded reads and root identity.

use super::indexed;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_store::StoreContext;
use std::path::PathBuf;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_store_context_groups_file_directory_and_config_reads_come_from_the_root", || {
        let t = indexed(&["src/a.ts", "src/b.ts"]);
        t.write("src/a.ts", "export const a = 1;\n");
        t.write("src/b.ts", "export const b = 2;\n");
        t.write("tsconfig.json", "{}\n");
        t.write("node_modules/lib/package.json", "{}\n");
        let ctx = StoreContext::new(&t.store, t.root());
        assert_eq!(ctx.read_file("tsconfig.json").as_deref(), Some("{}\n"));
        assert_eq!(ctx.read_file("missing.json"), None);
        assert!(ctx.file_exists("src/a.ts"));
        assert!(ctx.file_exists("node_modules/lib/package.json"));
        assert!(ctx.file_exists("src"));
        assert!(ctx.is_directory(""));
        assert!(ctx.is_directory("node_modules/lib"));
        assert!(!ctx.is_directory("src/a.ts"));
        assert_eq!(ctx.list_directories(""), ["node_modules", "src"]);
        assert_eq!(ctx.list_directories("node_modules"), ["lib"]);
        assert!(ctx.list_directories("src").is_empty());
        assert!(ctx.list_directories("nowhere").is_empty());
        assert!(ctx.errors.take().is_none());
    }),
    ("rit_store_context_groups_lexical_guard_rejects_escape_but_collapses_missing_parent", || {
        let t = indexed(&[]);
        t.write("src/a.ts", "export const a = 1;\n");
        t.write("../outside.ts", "export const outside = 1;\n");
        assert!(t.root().join("../outside.ts").is_file());
        assert!(!t.root().join("missing").exists());
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(!ctx.file_exists("../outside.ts"));
        assert!(ctx.file_exists("missing/../src/a.ts"));
        assert!(ctx.errors.take().is_none());
    }),
    #[cfg(unix)]
    ("rit_store_context_groups_in_root_symlink_can_point_outside_without_realpath_guard", || {
        let t = indexed(&[]);
        t.write("../outside.ts", "export const outside = 1;\n");
        std::os::unix::fs::symlink(t.root().join("../outside.ts"), t.root().join("link.ts")).unwrap();
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.file_exists("link.ts"));
        assert!(ctx.errors.take().is_none());
    }),
    ("rit_store_context_groups_absolute_outside_file_fails_existence_probe", || {
        let t = indexed(&[]);
        t.write("../outside.ts", "export const outside = 1;\n");
        let outside = t.root().parent().unwrap().join("outside.ts");
        assert!(outside.is_absolute() && outside.is_file());
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(!ctx.file_exists(outside.to_str().unwrap()));
        assert!(ctx.errors.take().is_none());
    }),
    ("rit_store_context_groups_directory_counts_only_inside_lexical_root", || {
        let t = indexed(&[]);
        t.write("src/a.ts", "export const a = 1;\n");
        t.write("../outside/a.ts", "export const a = 2;\n");
        assert!(t.root().join("src").is_dir());
        assert!(t.root().join("../outside").is_dir());
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.file_exists("src"));
        assert!(!ctx.file_exists("../outside"));
        assert!(ctx.errors.take().is_none());
    }),
    ("rit_store_context_groups_read_file_is_not_held_to_lexical_root", || {
        let t = indexed(&[]);
        t.write("../outside.ts", "export const outside = 1;\n");
        let ctx = StoreContext::new(&t.store, t.root());
        assert_eq!(
            ctx.read_file("../outside.ts").as_deref(),
            Some("export const outside = 1;\n")
        );
        assert!(ctx.errors.take().is_none());
    }),
    ("rit_store_context_groups_new_context_retains_store_catalogue_and_project_root", || {
        let t = indexed(&["src/a.ts"]);
        let ctx = StoreContext::new(&t.store, PathBuf::from("/work/app"));
        assert_eq!(ctx.project_root(), Some(PathBuf::from("/work/app")));
        assert_eq!(ctx.get_all_files(), ["src/a.ts"]);
        assert!(ctx.errors.take().is_none());
    }),
];
