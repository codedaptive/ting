//! Port of tsconfig-extends-aliases.test.ts: `paths` and `baseUrl` through `extends` chains, and a baseUrl alone.

use resolve_base_aliases::load_project_aliases;

mod lexical_root_flow {
    use super::*;
    use resolve_base_model::context::ResolutionContext;
    use resolve_context_memory::MemoryContext;

    #[test]
    fn zut_parity_extends_absolute_base_inherits_paths() {
        // The fork resolves absolute extends paths outside the project (path-aliases.ts:159).
        let ctx = MemoryContext::rooted_disk("/w/p", &[
            ("tsconfig.json", r#"{"extends":"/w/base.json"}"#.into()),
            ("../base.json", r#"{"compilerOptions":{"paths":{"@shared/*":["lib/*"]}}}"#.into()),
        ], &[]);
        assert_eq!(
            load_project_aliases(&ctx, "").map(|aliases| aliases.patterns.into_iter()
                .map(|pattern| (pattern.prefix, pattern.replacements)).collect::<Vec<_>>()),
            Some(vec![("@shared/".to_string(), vec!["lib/*".to_string()])])
        );
    }

    #[test]
    fn zut_lexical_root_extends_outside_the_root_keeps_its_paths() {
        let ctx = MemoryContext::rooted_disk("/w/p", &[
            ("tsconfig.json", r#"{"extends":"../base.json"}"#.into()),
            ("../base.json", r#"{"compilerOptions":{"baseUrl":".","paths":{"@shared/*":["lib/*"]}}}"#.into()),
        ], &[]);
        assert!(!ctx.file_exists("../base.json"));
        assert_eq!(
            load_project_aliases(&ctx, "").map(|aliases| aliases.patterns.into_iter()
                .map(|pattern| (pattern.prefix, pattern.replacements)).collect::<Vec<_>>()),
            Some(vec![("@shared/".to_string(), vec!["lib/*".to_string()])])
        );
    }
}
