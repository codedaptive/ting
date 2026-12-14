//! Port of tsconfig-extends-aliases.test.ts: `paths` and `baseUrl` through `extends` chains, and a baseUrl alone.

use resolve_base_aliases::{alias_and_base_url_candidates, apply_aliases, load_project_aliases};

mod integration {
    use super::*;
    use resolve_context_memory::MemoryContext;

    fn project(base: &str) -> MemoryContext {
        let mut ctx = MemoryContext::rooted_disk("/work/repo", &[], &[]);
        ctx.add_disk_file("tsconfig.json", r#"{"extends":"../shared/base.json"}"#);
        ctx.add_disk_file("../shared/base.json", base);
        ctx
    }

    #[test]
    fn zit_outside_root_reentry_inherited_paths() {
        let ctx = project(r#"{"compilerOptions":{"baseUrl":"../repo","paths":{"@pkg/*":["packages/b/*"]}}}"#);
        let aliases = load_project_aliases(&ctx, "").unwrap();
        assert_eq!(aliases.base_url, "../repo");
        assert_eq!(apply_aliases("@pkg/logger", &aliases), ["packages/b/logger"]);
    }

    #[test]
    fn zit_outside_root_reentry_inherited_base_url() {
        let ctx = project(r#"{"compilerOptions":{"baseUrl":"../repo","paths":{"@pkg/*":["packages/b/*"]}}}"#);
        let aliases = load_project_aliases(&ctx, "").unwrap();
        assert_eq!(alias_and_base_url_candidates("packages/b/logger", &aliases), ["packages/b/logger"]);
    }

    #[test]
    fn zit_outside_root_reentry_paths_without_base_url() {
        let ctx = project(r#"{"compilerOptions":{"paths":{"@pkg/*":["../repo/packages/b/*"]}}}"#);
        let aliases = load_project_aliases(&ctx, "").unwrap();
        assert_eq!(aliases.base_url, "../shared");
        assert_eq!(apply_aliases("@pkg/logger", &aliases), ["packages/b/logger"]);
    }

    #[test]
    fn zit_outside_root_reentry_still_rejects_outside_paths_and_base_url() {
        let ctx = project(r#"{"compilerOptions":{"baseUrl":".","paths":{"@pkg/*":["../other/*"]}}}"#);
        let aliases = load_project_aliases(&ctx, "").unwrap();
        assert!(apply_aliases("@pkg/logger", &aliases).is_empty());
        assert!(alias_and_base_url_candidates("packages/b/logger", &aliases).is_empty());
    }
}
