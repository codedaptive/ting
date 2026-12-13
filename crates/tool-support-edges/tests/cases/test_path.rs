use tool_support_edges::TEST_PATH;

#[test]
fn test_paths_use_whole_directory_names_and_anchored_suffixes() {
    for path in ["test/a.rs", "src/tests/a.rs", "spec/a", "src/SPECS/a", "__tests__/x", "src/__TESTS__/x"] {
        assert!(TEST_PATH.is_match(path), "{path}");
    }
    for path in ["testing/a", "src/mytests/a", "tests", "src/specs.txt"] {
        assert!(!TEST_PATH.is_match(path), "{path}");
    }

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
    for path in ["a.test.js.bak", "a.testing.ts", "a.test.mjsx.more", "a.spec.css", "a.test.xjs"] {
        assert!(!TEST_PATH.is_match(path), "{path}");
    }

    for path in ["x_test.go", "x_TEST.PY", "src/x_test.rb"] {
        assert!(TEST_PATH.is_match(path), "{path}");
    }
    for path in ["x_test.go.bak", "x_test.rs", "x_test.pyc"] {
        assert!(!TEST_PATH.is_match(path), "{path}");
    }
}
