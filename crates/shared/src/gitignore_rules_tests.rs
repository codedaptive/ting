// codechi:test zit
use super::GitignoreRules;

#[test]
fn matches_directory_rules_only_with_a_trailing_slash_and_at_any_depth() {
    let rules = GitignoreRules::from_lines(&["node_modules/", "/root-only.ts"]);
    assert!(rules.ignores("node_modules/"));
    assert!(rules.ignores("packages/app/node_modules/pkg/index.js"));
    assert!(!rules.ignores("node_modules"));
    assert!(rules.ignores("root-only.ts"));
    assert!(!rules.ignores("src/root-only.ts"));
}

#[test]
fn an_ignored_folder_wins_over_a_negated_path_below_it() {
    let rules = GitignoreRules::from_lines(&["a/", "!a/b.ts"]);
    assert!(rules.ignores("a/b.ts"));
    assert!(!rules.unignores("a/b.ts"));
    let reopened = GitignoreRules::from_lines(&["build/", "!**/src/**/build/"]);
    assert!(!reopened.ignores("src/build/page.tsx"));
    assert!(reopened.unignores("src/build/"));
    assert!(reopened.ignores("build/page.tsx"));
}

#[test]
fn matches_case_insensitively() {
    let rules = GitignoreRules::from_lines(&["build/"]);
    assert!(rules.ignores("web/Build/x.ts"));
}

#[test]
fn ignores_nothing_when_empty() {
    let rules = GitignoreRules::from_lines::<&str>(&[]);
    assert!(!rules.ignores("a/b.ts"));
    assert!(!rules.unignores("a/b.ts"));
}
