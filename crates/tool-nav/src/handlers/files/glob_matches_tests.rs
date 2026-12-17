// codechi:test zut
use super::glob_matches::glob_matches;

#[test]
fn matches_as_the_forks_unanchored_regex_does() {
    // Each answer read from Node: globToRegex(pattern).test(path), the fork's function.
    let cases = [
        ("*.tsx", "src/a.tsx", true),
        ("*.ts", "a.tsx", true),
        ("**/*.test.ts", "src/x/a.test.ts", true),
        ("**/*.test.ts", "a.test.ts", false),
        ("src/?.rs", "src/a.rs", true),
        ("src/?.rs", "src/ab.rs", false),
        ("a+b.(x)", "q/a+b.(x)", true),
        ("a.b", "axb", false),
        ("**/*Command.swift", "apps/x/Commands/DbCommand.swift", true),
        (
            "**/*Command.swift",
            "apps/x/Commands/DbCommandTests.swift",
            false,
        ),
        ("src/**", "lib/src/x", true),
        ("***.rs", "a/b.rs", true),
        ("{a}", "{a}", true),
        ("", "x", true),
        ("x*y", "x/y", false),
        ("a\\b", "a\\b", true),
    ];
    for (pattern, path, expected) in cases {
        assert_eq!(
            glob_matches(pattern, path),
            expected,
            "{pattern:?} {path:?}"
        );
    }
}

#[test]
fn a_double_star_stops_at_a_line_break_and_a_single_star_does_not() {
    assert!(!glob_matches("a**b", "a\nb"));
    assert!(glob_matches("a*b", "a\nb"));
}

#[test]
fn a_long_path_against_many_stars_stays_fast() {
    let path = "a/".repeat(500) + "z";
    assert!(!glob_matches("**a**a**a**a**a**b", &path));
}
