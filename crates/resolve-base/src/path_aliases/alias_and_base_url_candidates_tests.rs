// codechi:test zit
//! Candidates: the matched pattern's targets, then the specifier read from a declared baseUrl.

use super::{alias_and_base_url_candidates, AliasMap, AliasPattern};

fn map(declares_base_url: bool) -> AliasMap {
    AliasMap {
        base_url: "src".into(),
        project_root: None,
        declares_base_url,
        patterns: vec![AliasPattern {
            prefix: "@/".into(),
            suffix: String::new(),
            has_wildcard: true,
            replacements: vec!["lib/*".into()],
        }],
    }
}

fn rooted_map(base_url: &str) -> AliasMap {
    let mut aliases = map(true);
    aliases.base_url = base_url.into();
    aliases.project_root = Some("/tmp/repo".into());
    aliases
}

#[test]
fn zut_reentry_base_url_candidate_returns_inside_root() {
    assert_eq!(
        alias_and_base_url_candidates("packages/b/logger", &rooted_map("../repo")),
        ["packages/b/logger"]
    );
}

#[test]
fn zut_reentry_base_url_candidate_refuses_real_outside_path() {
    assert!(alias_and_base_url_candidates("packages/b/logger", &rooted_map("../shared")).is_empty());
}

#[test]
fn zut_reentry_base_url_candidate_drops_project_root_itself() {
    assert!(alias_and_base_url_candidates(".", &rooted_map("../repo")).is_empty());
}

#[test]
fn zut_reentry_base_url_without_root_still_refuses_escaping_path() {
    let mut aliases = map(true);
    aliases.base_url = "../repo".into();
    assert!(alias_and_base_url_candidates("packages/b/logger", &aliases).is_empty());
}

#[test]
fn zut_reentry_base_url_preserves_in_root_candidate() {
    assert_eq!(alias_and_base_url_candidates("packages/b/logger", &rooted_map("src")), ["src/packages/b/logger"]);
}

#[test]
fn zut_a_declared_base_url_adds_the_specifier_after_the_pattern_targets() {
    assert_eq!(
        alias_and_base_url_candidates("@/a", &map(true)),
        ["src/lib/a", "src/@/a"]
    );
}

#[test]
fn zut_without_a_declared_base_url_only_the_pattern_applies() {
    assert_eq!(
        alias_and_base_url_candidates("@/a", &map(false)),
        ["src/lib/a"]
    );
    assert!(alias_and_base_url_candidates("other", &map(false)).is_empty());
}

#[test]
fn zut_an_empty_or_escaping_base_url_candidate_is_dropped() {
    let mut aliases = map(true);
    aliases.base_url = String::new();
    assert!(alias_and_base_url_candidates(".", &aliases).is_empty());
    assert!(alias_and_base_url_candidates("../x", &aliases).is_empty());
}
