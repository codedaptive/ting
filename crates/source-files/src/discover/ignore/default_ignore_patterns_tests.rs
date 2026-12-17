// codechi:test rit
use crate::discover::default_ignore_patterns;
use ::shared::GitignoreRules;

#[test]
fn lists_the_dirs_then_globs_then_the_reincludes() {
    let patterns = default_ignore_patterns();
    assert_eq!(patterns.len(), 62 + 3 + 12 + 3 + 1);
    assert_eq!(patterns[0], "node_modules/");
    assert!(patterns.contains(&"**/res/values*/".to_string()));
    assert_eq!(patterns.last().map(String::as_str), Some("!**/src/**/build/"));
}

#[test]
fn ignores_dependency_and_build_trees_but_not_first_party_names() {
    let rules = GitignoreRules::from_lines(&default_ignore_patterns());
    for rel in ["node_modules/a.js", "a/dist/x.ts", "x.egg-info/PKG", "cmake-build-debug/a.c", "app/res/values-es/s.xml", "Pods/A.swift"] {
        assert!(rules.ignores(rel), "{rel}");
    }
    for rel in ["src/a.ts", "lib/a.ts", "packages/a/b.ts", "app/res/raw/a.js", "src/build/page.tsx", "src/main/java/com/build/A.java"] {
        assert!(!rules.ignores(rel), "{rel}");
    }
}
