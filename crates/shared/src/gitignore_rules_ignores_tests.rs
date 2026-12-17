// codechi:test zit
use super::GitignoreRules;

#[test]
fn a_negation_reopens_a_path_whose_folders_are_open() {
    let rules = GitignoreRules::from_lines(&["*.log", "!keep.log"]);
    assert!(rules.ignores("x.log"));
    assert!(!rules.ignores("keep.log"));
    assert!(rules.unignores("keep.log"));
    assert!(!rules.unignores("x.ts"));
}

#[test]
fn checks_every_folder_above_the_path() {
    let rules = GitignoreRules::from_lines(&["/deep/inner/"]);
    assert!(rules.ignores("deep/inner/a/b/c.ts"));
    assert!(!rules.ignores("deep/other/c.ts"));
}
