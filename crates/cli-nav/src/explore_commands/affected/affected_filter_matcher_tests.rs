// codechi:test zut
use super::affected_filter_matcher::affected_filter_matcher;

#[test]
fn zut_glob_patterns_match_whole_paths_with_fork_semantics() {
    let paths = ["other/tests/test_math_utils.py", "tests/test_math_utils.py", "tests/unit/deep/test_math_utils.py", "tests/unit/test_math_utils.py", "checks/math_check.py", "tests/test_math_utils.py.bak", "tests/.hidden.py", "apps/web/e2e/login.spec.ts", "e2e/login.spec.ts", "xe2e/login.spec.ts"];
    for (pattern, expected) in [
        ("tests/**/*.py", vec![0, 1, 2, 3, 6]),
        ("tests/*.py", vec![0, 1, 6]),
        ("/tests/*.py", vec![1, 6]),
        ("./tests/*.py", vec![1, 6]),
        ("/tests/**/*.py", vec![1, 2, 3, 6]),
        ("tests/", vec![0, 1, 2, 3, 5, 6]),
        ("test_*.py", vec![0, 1, 2, 3]),
        ("e2e/*.spec.ts", vec![7, 8]),
        ("/e2e/*.spec.ts", vec![8]),
        ("*.spec.ts", vec![7, 8, 9]),
        ("checks/*.py", vec![4]),
    ] {
        let matches = affected_filter_matcher(pattern).unwrap();
        let actual: Vec<_> = paths.iter().enumerate().filter_map(|(i, p)| matches(p).then_some(i)).collect();
        assert_eq!(actual, expected, "{pattern}");
    }
}

#[test]
fn zut_malformed_glob_returns_error() {
    assert!(affected_filter_matcher("[").is_err());
}
