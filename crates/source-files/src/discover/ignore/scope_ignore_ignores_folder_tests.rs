// codechi:test zut
use super::{defaults_only_ignore, ScopeIgnore};
use crate::discover::walk::ScopeIgnores;
use ::shared::GitignoreRules;

#[test]
fn folder_uses_parent_ignore_before_include() {
    let scope = ScopeIgnore {
        root_matcher: defaults_only_ignore(),
        embedded: vec![],
        defaults: defaults_only_ignore(),
        exclude: None,
        include: Some(GitignoreRules::from_lines(&["gen/*.rs"])),
        include_roots: vec!["gen/".into()],
        git_ignored_dirs: ["gen/".into()].into(),
    };
    for (rel, expected) in [("gen/sub/", true), ("src/sub/", false)] {
        assert_eq!(scope.ignores_folder(rel, &Default::default()), expected, "{rel}");
    }
}
