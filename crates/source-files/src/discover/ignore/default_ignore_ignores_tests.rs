// codechi:test rit
use crate::discover::default_ignore_patterns;
use ::shared::GitignoreRules;
use crate::discover::DefaultIgnore;

fn with_project(lines: &[&str]) -> DefaultIgnore {
    let mut all = default_ignore_patterns();
    all.extend(lines.iter().map(|line| line.to_string()));
    DefaultIgnore { rules: GitignoreRules::from_lines(&all), project_rules: Some(GitignoreRules::from_lines(lines)) }
}

#[test]
fn keeps_hand_written_source_in_src_build_and_drops_build_output() {
    let ig = with_project(&[]);
    assert!(!ig.ignores("src/build/page.tsx"));
    assert!(ig.ignores("src/build/bundle.js"));
    assert!(ig.ignores("src/build/node_modules/pkg/index.ts"));
    assert!(ig.ignores("build/index.ts"));
}

#[test]
fn the_projects_reinclude_keeps_every_type() {
    let folder = with_project(&["!src/build/"]);
    assert!(!folder.ignores("src/build/bundle.js"));
    assert!(!folder.ignores("src/build/legacy/helper.js"));
    assert!(folder.ignores("src/build/node_modules/pkg/index.js"));
    let inner = with_project(&["!src/build/legacy/"]);
    assert!(!inner.ignores("src/build/legacy/helper.js"));
    assert!(inner.ignores("src/build/bundle.js"));
    assert!(!with_project(&["!src/build/bundle.js"]).ignores("src/build/bundle.js"));
}

#[test]
fn a_defaults_only_matcher_drops_build_output_whatever() {
    let ig = DefaultIgnore { rules: GitignoreRules::from_lines(&default_ignore_patterns()), project_rules: None };
    assert!(ig.ignores("src/build/bundle.js"));
    assert!(!ig.ignores("src/build/page.tsx"));
}
