//! Port of tsconfig-extends-aliases.test.ts: `paths` and `baseUrl` through `extends` chains, and a baseUrl alone.

use resolve_base_aliases::{alias_and_base_url_candidates, apply_aliases, load_project_aliases};

mod integration {
    use super::*;
    use resolve_base_model::context::ResolutionContext;
    use resolve_base_model::test_support::DiskFake;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use ::shared::Node;

    struct DiskContext {
        dir: PathBuf,
        root: PathBuf,
        empty: DiskFake,
    }

    impl DiskContext {
        fn new(base: &str) -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let dir = std::env::temp_dir().join(format!(
                "tessera-alias-reentry-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir(&dir).unwrap();
            let root = dir.join("repo");
            std::fs::create_dir(&root).unwrap();
            std::fs::create_dir(dir.join("shared")).unwrap();
            std::fs::write(root.join("tsconfig.json"), r#"{"extends":"../shared/base.json"}"#).unwrap();
            std::fs::write(dir.join("shared/base.json"), base).unwrap();
            Self { empty: DiskFake::new(root.to_str().unwrap(), &[], &[]), dir, root }
        }
    }

    impl Drop for DiskContext {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.dir).unwrap();
        }
    }

    impl ResolutionContext for DiskContext {
        fn get_nodes_in_file(&self, path: &str) -> Vec<Node> { self.empty.get_nodes_in_file(path) }
        fn get_nodes_by_name(&self, name: &str) -> Vec<Node> { self.empty.get_nodes_by_name(name) }
        fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> { self.empty.get_nodes_by_qualified_name(name) }
        fn get_node_by_id(&self, id: &str) -> Option<Node> { self.empty.get_node_by_id(id) }
        fn get_all_files(&self) -> Vec<String> { self.empty.get_all_files() }
        fn is_indexed_file(&self, path: &str) -> bool { self.empty.is_indexed_file(path) }
        fn read_file(&self, path: &str) -> Option<String> { std::fs::read_to_string(self.root.join(path)).ok() }
        fn file_exists(&self, path: &str) -> bool {
            !resolve_base_paths::escapes_root(path) && self.root.join(path).exists()
        }
        fn is_directory(&self, path: &str) -> bool { self.root.join(path).is_dir() }
        fn list_directories(&self, path: &str) -> Vec<String> { self.empty.list_directories(path) }
        fn get_supertype_nodes(&self, id: &str) -> Vec<Node> { self.empty.get_supertype_nodes(id) }
        fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> { self.empty.get_unresolved_supertype_names(id) }
        fn project_root(&self) -> Option<PathBuf> { Some(self.root.clone()) }
    }

    #[test]
    fn zit_outside_root_reentry_inherited_paths() {
        let ctx = DiskContext::new(r#"{"compilerOptions":{"baseUrl":"../repo","paths":{"@pkg/*":["packages/b/*"]}}}"#);
        let aliases = load_project_aliases(&ctx, "").unwrap();
        assert_eq!(aliases.base_url, "../repo");
        assert_eq!(apply_aliases("@pkg/logger", &aliases), ["packages/b/logger"]);
    }

    #[test]
    fn zit_outside_root_reentry_inherited_base_url() {
        let ctx = DiskContext::new(r#"{"compilerOptions":{"baseUrl":"../repo","paths":{"@pkg/*":["packages/b/*"]}}}"#);
        let aliases = load_project_aliases(&ctx, "").unwrap();
        assert_eq!(alias_and_base_url_candidates("packages/b/logger", &aliases), ["packages/b/logger"]);
    }

    #[test]
    fn zit_outside_root_reentry_paths_without_base_url() {
        let ctx = DiskContext::new(r#"{"compilerOptions":{"paths":{"@pkg/*":["../repo/packages/b/*"]}}}"#);
        let aliases = load_project_aliases(&ctx, "").unwrap();
        assert_eq!(aliases.base_url, "../shared");
        assert_eq!(apply_aliases("@pkg/logger", &aliases), ["packages/b/logger"]);
    }

    #[test]
    fn zit_outside_root_reentry_still_rejects_outside_paths_and_base_url() {
        let ctx = DiskContext::new(r#"{"compilerOptions":{"baseUrl":".","paths":{"@pkg/*":["../other/*"]}}}"#);
        let aliases = load_project_aliases(&ctx, "").unwrap();
        assert!(apply_aliases("@pkg/logger", &aliases).is_empty());
        assert!(alias_and_base_url_candidates("packages/b/logger", &aliases).is_empty());
    }
}
