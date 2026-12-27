// codechi:test zut
use super::{defaults_only_ignore, ScopeIgnore};
use crate::discover::walk::ScopeIgnores;
use ::shared::GitignoreRules;

fn scope_with_ignored_gen() -> ScopeIgnore {
    ScopeIgnore {
        root_matcher: defaults_only_ignore(),
        embedded: vec![],
        defaults: defaults_only_ignore(),
        exclude: None,
        include: Some(GitignoreRules::from_lines(&["gen/*.rs"])),
        include_roots: vec!["gen/".into()],
        git_ignored_dirs: ["gen/".into()].into(),
    }
}

#[test]
fn named_folder_uses_parent_ignore_before_include() {
    let scope = scope_with_ignored_gen();
    for (name, rel, expected) in [
        ("ignored parent", "gen/sub/", true),
        ("unignored parent", "src/sub/", false),
    ] {
        assert_eq!(scope.ignores_named_folder(rel), expected, "{name}");
    }
}

#[test]
fn folder_uses_parent_ignore_before_include() {
    let scope = scope_with_ignored_gen();
    for (rel, expected) in [("gen/sub/", true), ("src/sub/", false)] {
        assert_eq!(scope.ignores_folder(rel, &Default::default()), expected, "{rel}");
    }
}
