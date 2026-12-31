// codechi:test zut
use super::test_path::TEST_PATH;

#[test]
fn recognizes_test_directories_at_root_and_nested_case_insensitively() {
    for path in [
        "test/a.rs",
        "src/tests/a.rs",
        "spec/a",
        "src/SPECS/a",
        "__tests__/x",
        "src/__TESTS__/x",
    ] {
        assert!(TEST_PATH.is_match(path), "{path}");
    }
    for path in ["testing/a", "src/mytests/a", "tests", "src/specs.txt"] {
        assert!(!TEST_PATH.is_match(path), "{path}");
    }
}

#[test]
fn recognizes_js_ts_test_and_spec_suffixes_only_at_end() {
    for path in [
        "a.test.js",
        "a.spec.ts",
        "a.TEST.jsx",
        "a.SPEC.tsx",
        "x.test.mjs",
        "x.spec.cjs",
        "x.test.mts",
        "x.spec.ctsx",
    ] {
        assert!(TEST_PATH.is_match(path), "{path}");
    }
    for path in [
        "a.test.js.bak",
        "a.testing.ts",
        "a.test.mjsx.more",
        "a.spec.css",
        "a.test.xjs",
    ] {
        assert!(!TEST_PATH.is_match(path), "{path}");
    }
}

#[test]
fn recognizes_go_python_and_ruby_test_suffixes_only_at_end() {
    for path in ["x_test.go", "x_TEST.PY", "src/x_test.rb"] {
        assert!(TEST_PATH.is_match(path), "{path}");
    }
    for path in ["x_test.go.bak", "x_test.rs", "x_test.pyc"] {
        assert!(!TEST_PATH.is_match(path), "{path}");
    }
}
