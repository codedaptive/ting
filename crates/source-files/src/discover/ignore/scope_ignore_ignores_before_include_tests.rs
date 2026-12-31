// codechi:test zut
use crate::discover::{defaults_only_ignore, ScopeIgnore};
use ::shared::GitignoreRules;

#[test]
fn zut_include_root_keeps_ignored_folder_walkable_only_after_include() {
    let scope = ScopeIgnore {
        root_matcher: defaults_only_ignore(),
        embedded: vec![],
        defaults: defaults_only_ignore(),
        exclude: None,
        include: Some(GitignoreRules::from_lines(&["gen/*.rs"])),
        include_roots: vec!["gen/".into()],
        git_ignored_dirs: ["gen/".into()].into(),
    };
    assert!(!scope.ignores("gen/x/"));
    assert!(scope.ignores_before_include("gen/x/"));
}
