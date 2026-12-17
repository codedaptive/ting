// codechi:test rit
// Real git repositories and a real store: integration.
mod integration {
    use super::super::handle_orphans;
    use ::server_core::protocol::ToolResult;
    use ::shared::test_repo::init_repo;
    use ::shared::test_support::TempDir;
    use ::store::location::database_path;
    use ::store::Store;
    use ::tool_support::project::IndexedProject;
    use serde_json::{json, Value};

    /// `handle_orphans` with `args` on a committed git repository holding an empty index.
    fn answer(label: &str, args: Value) -> ToolResult {
        let tmp = TempDir::new(label);
        let root = init_repo(&tmp.join("repo"));
        Store::open_writer(&database_path(&root)).unwrap().close().unwrap();
        let project = IndexedProject::open(&root).unwrap();
        handle_orphans(&project, args.as_object().unwrap(), None)
    }

    #[test]
    fn a_missing_base_answers_the_required_guidance() {
        let result = answer("orphans-handle-no-base", json!({}));
        assert!(!result.is_error);
        assert_eq!(result.content[0].text, "✗ base is required: the git ref to compare against, e.g. \"origin/main\". Orphans lists the symbols added since the merge base of base and HEAD.");
    }

    #[test]
    fn a_non_string_format_answers_the_format_guidance() {
        let result = answer("orphans-handle-format", json!({"base": "HEAD", "format": 3}));
        assert!(!result.is_error);
        assert_eq!(result.content[0].text, "✗ format must be text or json.");
    }

    #[test]
    fn an_unknown_base_answers_guidance_not_an_error() {
        let result = answer("orphans-handle-bad-base", json!({"base": "no-such-ref"}));
        assert!(!result.is_error);
        assert_eq!(result.content[0].text, "✗ base ref \"no-such-ref\" is not in this checkout.\n  In CI, fetch enough history for the merge base: actions/checkout with `fetch-depth: 0`.");
    }

    #[test]
    fn a_known_base_answers_the_report() {
        let result = answer("orphans-handle-report", json!({"base": "HEAD"}));
        let text = &result.content[0].text;
        assert!(!result.is_error, "{text}");
        assert!(text.lines().next().unwrap().starts_with("orphans — "), "{text}");
        assert!(text.contains("added symbols: 0"), "{text}");
    }
}
