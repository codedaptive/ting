// codechi:test rit
use ::shared::GitignoreRules;
use crate::discover::DefaultIgnore;

#[test]
fn without_project_rules_is_its_rules_plus_the_build_output_rule() {
    let ig = DefaultIgnore { rules: GitignoreRules::from_lines(&["*.log"]), project_rules: None };
    assert!(ig.ignores("a.log"));
    assert!(ig.ignores("src/build/x.js"));
    assert!(!ig.ignores("src/x.js"));
}
