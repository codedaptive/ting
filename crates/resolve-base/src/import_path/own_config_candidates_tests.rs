// codechi:test zit
//! `own_config_candidates`: where the importing app's config reads a bare specifier from.

use serde_json::json;

use super::own_config_candidates::own_config_candidates;
use super::test_fixture::project;
use crate::project_config::ProjectConfig;
use ::shared::Language;

fn candidates(import: &str, language: Language, config: serde_json::Value) -> Option<Vec<String>> {
    let ctx = project(&[], &[("tsconfig.json", config)]);
    own_config_candidates(
        import,
        "src/a.ts",
        language,
        &ctx,
        &ProjectConfig::default(),
    )
}

#[test]
fn a_bare_specifier_reads_paths_then_base_url() {
    let config = json!({"compilerOptions": {"baseUrl": "src", "paths": {"@x/*": ["x/*"]}}});
    assert_eq!(
        candidates("@x/a", Language::Typescript, config.clone()),
        Some(vec!["src/x/a".to_string(), "src/@x/a".to_string()])
    );
    assert_eq!(
        candidates("lib/a", Language::Typescript, config),
        Some(vec!["src/lib/a".to_string()])
    );
}

#[test]
fn a_rooted_specifier_reads_paths_only() {
    let config = json!({"compilerOptions": {"baseUrl": ".", "paths": {"/*": ["*"]}}});
    assert_eq!(
        candidates("/imports/a", Language::Javascript, config),
        Some(vec!["imports/a".to_string()])
    );
    let base_only = json!({"compilerOptions": {"baseUrl": "."}});
    assert_eq!(
        candidates("/imports/a", Language::Javascript, base_only),
        None
    );
}

#[test]
fn a_scheme_a_protocol_relative_or_empty_specifier_and_other_languages_have_none() {
    let config = json!({"compilerOptions": {"baseUrl": "."}});
    for import in ["node:fs", "https://x/y", "virtual:pwa", "//cdn/x", ""] {
        assert_eq!(
            candidates(import, Language::Typescript, config.clone()),
            None,
            "{import}"
        );
    }
    assert_eq!(candidates("lib/a", Language::Python, config), None);
}

#[test]
fn no_config_has_no_candidates() {
    let ctx = project(&[], &[]);
    assert_eq!(
        own_config_candidates(
            "lib/a",
            "src/a.ts",
            Language::Typescript,
            &ctx,
            &ProjectConfig::default()
        ),
        None
    );
}
