// codechi:test zit
//! Port of path-alias-overlap.test.ts (the unit cases): a wildcard whose prefix and suffix overlap.

use super::{apply_aliases, AliasMap, AliasPattern};

fn map(base_url: &str, patterns: &[(&str, &str, bool, &[&str])]) -> AliasMap {
    AliasMap {
        base_url: base_url.into(),
        project_root: None,
        declares_base_url: true,
        patterns: patterns
            .iter()
            .map(|(prefix, suffix, has_wildcard, targets)| AliasPattern {
                prefix: (*prefix).into(),
                suffix: (*suffix).into(),
                has_wildcard: *has_wildcard,
                replacements: targets.iter().map(|t| (*t).into()).collect(),
            })
            .collect(),
    }
}

fn rooted_map(base_url: &str, patterns: &[(&str, &str, bool, &[&str])]) -> AliasMap {
    let mut aliases = map(base_url, patterns);
    aliases.project_root = Some("/tmp/repo".into());
    aliases
}

#[test]
fn zut_reentry_paths_target_under_returning_base_url() {
    let aliases = rooted_map("../repo", &[("@pkg/", "", true, &["packages/b/*"])]);
    assert_eq!(apply_aliases("@pkg/logger", &aliases), ["packages/b/logger"]);
}

#[test]
fn zut_reentry_paths_target_explicitly_returns_to_root() {
    let aliases = rooted_map("", &[("@pkg/", "", true, &["../repo/packages/b/*"])]);
    assert_eq!(apply_aliases("@pkg/logger", &aliases), ["packages/b/logger"]);
}

#[test]
fn zut_reentry_paths_still_refuses_a_real_outside_target() {
    let aliases = rooted_map("", &[("@pkg/", "", true, &["../other/*"])]);
    assert!(apply_aliases("@pkg/logger", &aliases).is_empty());
}

#[test]
fn zut_reentry_paths_without_root_still_refuses_escaping_target() {
    let aliases = map("../repo", &[("@pkg/", "", true, &["packages/b/*"])]);
    assert!(apply_aliases("@pkg/logger", &aliases).is_empty());
}

#[test]
fn zut_reentry_paths_preserves_in_root_target() {
    let aliases = rooted_map("src", &[("@pkg/", "", true, &["packages/b/*"])]);
    assert_eq!(apply_aliases("@pkg/logger", &aliases), ["src/packages/b/logger"]);
}

/// The fork keeps a `paths` target that lands on the root itself as `""` (path-aliases.ts:395-396) and its resolver
/// probes it like any candidate (import-resolver.ts:1465-1468); only the baseUrl candidate drops it (:417).
#[test]
fn zut_reentry_paths_target_on_the_root_itself_is_kept_empty() {
    let aliases = rooted_map("../shared", &[("@root", "", false, &["../repo"])]);
    assert_eq!(apply_aliases("@root", &aliases), [""]);
}

#[test]
fn zut_does_not_match_a_specifier_that_leaves_nothing_for_the_wildcard() {
    let aliases = map("src", &[("@x/", "/index", true, &["widgets/*/index"])]);
    assert!(apply_aliases("@x/index", &aliases).is_empty());
    assert_eq!(
        apply_aliases("@x/button/index", &aliases),
        ["src/widgets/button/index"]
    );
}

#[test]
fn zut_falls_through_to_the_next_pattern_that_does_match() {
    let aliases = map(
        "src",
        &[
            ("@x/", "/index", true, &["widgets/*/index"]),
            ("@x/", "", true, &["lib/*"]),
        ],
    );
    assert_eq!(apply_aliases("@x/index", &aliases), ["src/lib/index"]);
    assert_eq!(
        apply_aliases("@x/button/index", &aliases),
        ["src/widgets/button/index"]
    );
}

#[test]
fn zut_still_accepts_an_empty_capture_when_the_specifier_is_exactly_the_prefix_plus_the_suffix() {
    let aliases = map("src", &[("@x/", "/index", true, &["widgets/*/index"])]);
    assert_eq!(apply_aliases("@x//index", &aliases), ["src/widgets/index"]);
}

#[test]
fn zut_a_literal_pattern_must_match_exactly() {
    let aliases = map(
        "",
        &[("config", "", false, &["src/config.ts", "alt/config.ts"])],
    );
    assert_eq!(
        apply_aliases("config", &aliases),
        ["src/config.ts", "alt/config.ts"]
    );
    assert!(apply_aliases("config/x", &aliases).is_empty());
}

#[test]
fn zut_a_rewrite_that_escapes_the_project_is_skipped_but_a_dotted_folder_is_not() {
    let aliases = map(
        "",
        &[
            ("@out/", "", true, &["../outside/*"]),
            ("@in/", "", true, &["..generated/*"]),
        ],
    );
    assert!(apply_aliases("@out/x", &aliases).is_empty());
    assert_eq!(apply_aliases("@in/x", &aliases), ["..generated/x"]);
}
