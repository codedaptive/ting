// codechi:test zit
use crate::discover::defaults_only_ignore;

#[test]
fn applies_the_defaults_alone() {
    let ig = defaults_only_ignore();
    assert!(ig.ignores("node_modules/"));
    assert!(ig.ignores("a/vendor/x.go"));
    assert!(!ig.ignores("a/src/x.go"));
    assert!(ig.ignores("src/build/bundle.js"));
}
