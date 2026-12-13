//! `load_project_aliases` joins `StoreContext`, a real Store and disk configs for root-target extends.
//! Absolute-root and ./ specs inherit ../root.json, not the in-root .json decoy.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::path_aliases::load_project_aliases;
use ::resolve_base_store::StoreContext;
use crate::support::TempStore;

const SIBLING_CONFIG: &str = r#"{"compilerOptions":{"paths":{"@sibling/*":["lib/*"]}}}"#;
const WRONG_CONFIG: &str = r#"{"compilerOptions":{"paths":{"@wrong/*":["wrong/*"]}}}"#;

fn assert_sibling_paths(t: &TempStore) {
    // TempStore names its project directory root/; both candidates stay inside this throwaway fixture's parent.
    t.write("../root.json", SIBLING_CONFIG);
    t.write(".json", WRONG_CONFIG);
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(
        ctx.read_file("../root.json").as_deref(),
        Some(SIBLING_CONFIG)
    );
    assert_eq!(ctx.read_file(".json").as_deref(), Some(WRONG_CONFIG));

    let aliases = load_project_aliases(&ctx, "").expect("inherit the sibling root.json config");
    assert_eq!(
        aliases.base_url, "..",
        "paths are rooted at the sibling config's parent"
    );
    assert!(!aliases.declares_base_url);
    assert_eq!(aliases.patterns.len(), 1);
    let inherited = &aliases.patterns[0];
    assert_eq!(inherited.prefix, "@sibling/");
    assert_eq!(inherited.suffix, "");
    assert!(inherited.has_wildcard);
    assert_eq!(inherited.replacements, ["lib/*"]);
    assert!(ctx.errors.take().is_none());
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_store_context_root_target_extends_absolute_root_inherits_sibling_json_paths", || {
        let t = crate::support::temp_store("root-target-extends-absolute");
        assert!(t.root().is_absolute());
        t.write(
            "tsconfig.json",
            &serde_json::json!({"extends": t.root()}).to_string(),
        );
        assert_sibling_paths(&t);
    }),
    ("rit_store_context_root_target_extends_dot_slash_inherits_sibling_json_paths", || {
        let t = crate::support::temp_store("root-target-extends-relative");
        t.write("tsconfig.json", r#"{"extends":"./"}"#);
        assert_sibling_paths(&t);
    }),
];
