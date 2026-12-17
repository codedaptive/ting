// codechi:test zit
use super::GitignoreRules;

#[test]
fn looks_at_the_folders_above_only() {
    let rules = GitignoreRules::from_lines(&["/deep/inner/", "*.log"]);
    assert!(rules.ancestor_ignored("deep/inner/a/b/c.ts"));
    assert!(!rules.ancestor_ignored("deep/inner/"));
    assert!(!rules.ancestor_ignored("x.log"));
}
