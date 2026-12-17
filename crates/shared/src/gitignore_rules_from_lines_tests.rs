// codechi:test zit
use super::GitignoreRules;

#[test]
fn reads_braces_literally_as_git_does() {
    let rules = GitignoreRules::from_lines(&["*.{js,ts}", "a{b"]);
    assert!(!rules.ignores("app.js"));
    assert!(!rules.ignores("app.ts"));
    assert!(rules.ignores("x.{js,ts}"));
    assert!(rules.ignores("a{b"));
}

#[test]
fn keeps_an_escaped_brace_escaped() {
    let rules = GitignoreRules::from_lines(&["\\{draft\\}.md"]);
    assert!(rules.ignores("{draft}.md"));
}

#[test]
fn drops_a_line_that_does_not_compile_and_keeps_the_rest() {
    let rules = GitignoreRules::from_lines(&["dist/", "\\\\["]);
    assert!(rules.ignores("dist/"));
    assert!(!rules.ignores("src/app.ts"));
}
