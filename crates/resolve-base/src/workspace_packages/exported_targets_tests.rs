// codechi:test zut
//! `exports` subpath keys: exact, then the longest single-star pattern.

use super::exported_targets::exported_targets;

fn exports() -> Vec<(String, Vec<String>)> {
    let entry = |k: &str, v: &[&str]| (k.to_string(), v.iter().map(|s| s.to_string()).collect());
    vec![
        entry(".", &["pkg/src/index.ts"]),
        entry("./utils", &["pkg/src/utils.ts"]),
        entry(
            "./schema/*",
            &["pkg/src/schema/*.ts", "pkg/src/schema/*/index.ts"],
        ),
        entry("./schema/internal/*", &["pkg/src/private/*.ts"]),
        entry("./two/*/*", &["never"]),
    ]
}

#[test]
fn an_exact_key_wins() {
    assert_eq!(
        exported_targets(&exports(), "./utils"),
        ["pkg/src/utils.ts"]
    );
    assert_eq!(exported_targets(&exports(), "."), ["pkg/src/index.ts"]);
}

#[test]
fn a_star_pattern_fills_in_every_star_of_each_target() {
    assert_eq!(
        exported_targets(&exports(), "./schema/user"),
        ["pkg/src/schema/user.ts", "pkg/src/schema/user/index.ts"]
    );
}

#[test]
fn the_longest_prefix_wins_and_a_double_star_pattern_is_skipped() {
    assert_eq!(
        exported_targets(&exports(), "./schema/internal/x"),
        ["pkg/src/private/x.ts"]
    );
    assert!(exported_targets(&exports(), "./two/a/b").is_empty());
    assert!(exported_targets(&exports(), "./missing").is_empty());
}

#[test]
fn a_suffix_pattern_needs_the_suffix() {
    let exports = vec![("./feature/*.js".to_string(), vec!["src/*.ts".to_string()])];
    assert_eq!(exported_targets(&exports, "./feature/a.js"), ["src/a.ts"]);
    assert!(exported_targets(&exports, "./feature/a.css").is_empty());
}
