// codechi:test zit
use std::collections::HashSet;

use crate::discover::defaults_only_ignore;
use crate::discover::ScopeIgnore;

#[test]
fn with_nothing_configured_applies_the_root_matcher() {
    let scope = ScopeIgnore {
        root_matcher: defaults_only_ignore(),
        embedded: Vec::new(),
        defaults: defaults_only_ignore(),
        exclude: None,
        include: None,
        include_roots: Vec::new(),
        git_ignored_dirs: HashSet::new(),
    };
    assert!(scope.ignores("dist/a.ts"));
    assert!(!scope.ignores("src/a.ts"));
}
