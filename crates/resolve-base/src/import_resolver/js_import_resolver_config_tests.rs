// codechi:test zit
//! `JsImportResolver::config`: the resolver's own configuration, the one its import resolution loads.

use super::js_import_resolver::JsImportResolver;

#[test]
fn zut_config_is_the_same_one_across_calls_and_each_resolver_has_its_own() {
    let a = JsImportResolver::new();
    let b = JsImportResolver::new();
    assert!(std::ptr::eq(a.config(), a.config()));
    assert!(!std::ptr::eq(a.config(), b.config()));
}

mod integration {
    use serde_json::json;

    use super::super::js_import_resolver::JsImportResolver;
    use super::super::test_fixture::{decl, project};
    use crate::context::MemoryContext;
    use crate::driver::ImportStrategy;
    use crate::test_support::uref;
    use ::shared::EdgeKind;
    use ::shared::Language;
    use ::shared::NodeKind;

    /// It runs the resolver's real import resolution (context reads, its memos).
    #[test]
    fn zit_config_keeps_the_aliases_import_resolution_loaded() {
        let mut ctx = project(
            &[
                ("src/config.ts", "export const themes = [];\n"),
                ("src/use.ts", "import { themes } from 'config';\n"),
            ],
            vec![decl(NodeKind::Constant, "themes", "src/config.ts", 1, true)],
        );
        ctx.add_disk_file(
            "tsconfig.json",
            &json!({"compilerOptions": {"baseUrl": "src"}}).to_string(),
        );
        let resolver = JsImportResolver::new();
        let r = uref(
            "src/use.ts",
            "themes",
            EdgeKind::Imports.into(),
            "src/use.ts",
            Language::Typescript,
            1,
        );
        let found = ImportStrategy::resolve_via_import(&resolver, &r, &ctx).map(|m| m.target_node_id);
        assert_eq!(found.as_deref(), Some("themes@src/config.ts:1"));
        // A context with no tsconfig: only the aliases the resolution above loaded can answer.
        let loaded = resolver
            .config()
            .aliases(&MemoryContext::default())
            .map(|m| m.base_url.clone());
        assert_eq!(loaded.as_deref(), Some("src"));
    }
}
