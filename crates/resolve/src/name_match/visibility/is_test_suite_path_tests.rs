// codechi:test zut
//! Which files are test suites (fork `isTestSuitePath`).

use super::is_test_suite_path::is_test_suite_path;

#[test]
fn a_suites_file_is_one_by_its_name() {
    for path in [
        "lib/test_parser.py",
        "src/parser.test.ts",
        "src/parser_unittest.cc",
        "src/parser.spec.js",
        "app/ParserTest.kt",
        "app/ParserTests.swift",
        "app/ParserTestCase.m",
    ] {
        assert!(is_test_suite_path(path), "{path}");
    }
}

#[test]
fn a_file_in_a_suites_directory_is_one() {
    for path in [
        "test/functional/entity/Record.ts",
        "pkg/tests/helpers.rs",
        "web/__tests__/App.tsx",
        "spec/models/user.rb",
        "e2e/login.ts",
        "base/unittests/io.cc",
        "base/strings_unittest/io.cc",
        "src/test/java/app/InterceptorTest.java",
        "Sources/AppTests/Support.swift",
    ] {
        assert!(is_test_suite_path(path), "{path}");
    }
}

#[test]
fn shipped_test_support_is_a_test_path_but_no_suite() {
    for path in [
        "src/testing/stub.ts",
        "pkg/fakes/clock.go",
        "kotlinx-coroutines-test/src/TestDispatcher.kt",
    ] {
        assert!(!is_test_suite_path(path), "{path}");
    }
}

#[test]
fn production_names_that_only_look_like_tests_are_none() {
    for path in [
        "okhttp/src/main/java/ConnectionSpec.java",
        "web/hooks/useTests.ts",
        "src/latest.kt",
        "src/columns.ts",
    ] {
        assert!(!is_test_suite_path(path), "{path}");
    }
}
