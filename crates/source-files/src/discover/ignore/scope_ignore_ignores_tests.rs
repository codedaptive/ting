// codechi:test rit
use std::collections::HashSet;

use crate::discover::default_ignore_patterns;
use crate::discover::defaults_only_ignore;
use ::shared::GitignoreRules;
use crate::discover::DefaultIgnore;
use crate::discover::ScopeIgnore;

fn matcher(project: &[&str]) -> DefaultIgnore {
    let mut all = default_ignore_patterns();
    all.extend(project.iter().map(|l| l.to_string()));
    DefaultIgnore { rules: GitignoreRules::from_lines(&all), project_rules: Some(GitignoreRules::from_lines(project)) }
}

fn scope(embedded: &[(&str, &[&str])], git_ignored: &[&str]) -> ScopeIgnore {
    ScopeIgnore {
        root_matcher: matcher(&["/packages/"]),
        embedded: embedded.iter().map(|(root, rules)| (root.to_string(), matcher(rules))).collect(),
        defaults: defaults_only_ignore(),
        exclude: Some(GitignoreRules::from_lines(&["static/"])),
        include: Some(GitignoreRules::from_lines(&["local/src/"])),
        include_roots: vec!["local/src/".into()],
        git_ignored_dirs: git_ignored.iter().map(|d| d.to_string()).collect::<HashSet<_>>(),
    }
}

#[test]
fn embedded_repos_answer_to_their_own_rules_and_their_ancestors_stay_walkable() {
    let scope = scope(&[("packages/proj-a/", &["build/"])], &[]);
    assert!(!scope.ignores("packages/proj-a/src/auth.ts"));
    assert!(scope.ignores("packages/proj-a/build/out.ts"));
    assert!(!scope.ignores("packages/proj-a/"));
    assert!(scope.ignores("packages/stray.ts"));
    assert!(!scope.ignores("packages/"));
    assert!(scope.ignores("node_modules/dep/index.ts"));
    assert!(!scope.ignores("src/app.ts"));
}

#[test]
fn exclude_wins_and_include_reopens_without_reviving_defaults() {
    let scope = scope(&[], &["local/"]);
    assert!(scope.ignores("a/static/x.ts"));
    assert!(!scope.ignores("local/src/a.ts"));
    assert!(!scope.ignores("local/"));
    assert!(scope.ignores("local/other.ts"));
    assert!(scope.ignores("local/src/node_modules/x.ts"));
}

#[test]
fn reported_folders_are_literal_prefixes() {
    let scope = scope(&[], &["[draft]/", "app/src/"]);
    assert!(scope.ignores("[draft]/a.ts"));
    assert!(!scope.ignores("d/a.ts"));
    assert!(scope.ignores("app/src/a.ts"));
    assert!(!scope.ignores("lib/app/src/a.ts"));
}
