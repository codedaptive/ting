// codechi:test zit
use super::GitignoreRules;

#[test]
fn is_a_negation_whose_folders_are_open() {
    let rules = GitignoreRules::from_lines(&["*.log", "!keep.log", "a/", "!a/b.ts"]);
    assert!(rules.unignores("keep.log"));
    assert!(!rules.unignores("x.log"));
    assert!(!rules.unignores("x.ts"));
    assert!(!rules.unignores("a/b.ts"));
}
