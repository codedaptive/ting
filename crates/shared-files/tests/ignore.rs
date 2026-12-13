use shared_files::GitignoreRules;

#[test]
fn matches_directory_rules_only_with_a_trailing_slash_and_at_any_depth() {
    let rules = GitignoreRules::from_lines(&["node_modules/", "/root-only.ts"]);
    assert!(rules.ignores("node_modules/"));
    assert!(rules.ignores("packages/app/Node_Modules/pkg/index.js"));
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
fn braces_are_literal_and_a_bad_pattern_does_not_discard_other_rules() {
    let rules = GitignoreRules::from_lines(&["*.{js,ts}", "\\\\[", r"\{draft\}.md", "*.log"]);
    assert!(!rules.ignores("app.js"));
    assert!(rules.ignores("x.{js,ts}"));
    assert!(rules.ignores("{draft}.md"));
    assert!(rules.ignores("src/debug.log"));
}
