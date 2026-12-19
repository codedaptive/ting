// codechi:test zut
use super::is_blast_test_path::is_blast_test_path;
use ::shared::DeclaredTests;

#[test]
fn is_blast_test_path_takes_the_test_path_rule_or_a_declared_test() {
    for (path, declared, expected) in [
        ("src/tests/a.rs", false, true),
        ("src/a.test.ts", false, true),
        ("pkg/a_test.go", false, true),
        ("src/check.rs", false, false),
        ("src/a.test.rs", false, false),
        ("src/check.rs", true, true),
    ] {
        let paths = if declared { [path.to_string()].into() } else { Default::default() };
        let _scope = DeclaredTests::enter(paths);
        assert_eq!(is_blast_test_path(path), expected, "{path} declared={declared}");
    }
}
