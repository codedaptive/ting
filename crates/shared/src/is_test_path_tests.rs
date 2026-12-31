// codechi:test zut
//! `is_test_path`: the fork's `__tests__/is-test-file.test.ts` cases for `isTestPath`. (`is_test_file`, the wider
//! predicate, stays in tools with its own tests.)

use super::is_test_path;

fn all(paths: &[&str], expected: bool) {
    for p in paths {
        assert_eq!(is_test_path(p), expected, "is_test_path {p}");
    }
}

#[test]
fn flags_googles_unittest_named_files() {
    all(
        &[
            "src/google/protobuf/wire_format_unittest.cc",
            "src/google/protobuf/wire_format_unittest.h",
            "src/compiler/register-allocator-unittest.cpp",
            "lib/parser.unittest.js",
            "tools/run_all_unittests.cc",
            "build/android/pylib/device_unittest.py",
        ],
        true,
    );
}

#[test]
fn does_not_flag_a_file_merely_named_unittest() {
    all(&["cmd/promtool/unittest.go", "Lib/unittest/case.py"], false);
}

#[test]
fn flags_everything_in_a_unittests_or_foo_unittest_directory() {
    all(
        &[
            "llvm/unittests/ADT/CountCopyAndMove.h",
            "unittests/ADT/FoldingSet.cpp",
            "clang-tools-extra/clangd/unittests/Annotations.cpp",
            "src/client/windows/unittests/dump_analysis.cc",
            "src/dcheck_unittest/glog_dcheck.cc",
            "src/includes_unittest/glog_includes_logging.cc",
            "tools/net-unittests/fake_socket.py",
        ],
        true,
    );
}

#[test]
fn does_not_flag_a_bare_unittest_directory() {
    all(
        &[
            "Lib/unittest/mock.py",
            "Lib/unittest/__init__.py",
            "third-party/unittest/googletest/src/gtest.cc",
            "unittest2/case.py",
        ],
        false,
    );
}

#[test]
fn an_example_is_no_test_path() {
    assert!(!is_test_path("examples/basic/src/index.ts"));
}

#[test]
fn reads_word_characters_as_ascii() {
    // `[\w.]+[-_]test/`: a non-ASCII letter is not a word character in the fork's regex.
    assert!(is_test_path("core/data-test/a.kt"));
    assert!(!is_test_path("core/é-test/a.kt"));
}

#[test]
fn file_names_and_directories_are_read_by_the_ecosystems_conventions() {
    all(
        &[
            "test_utils.py",
            "src/test.js",
            "src/user.test.ts",
            "src/user_spec.rb",
            "app/UserTests.swift",
            "tests/helper.go",
            "pkg/__tests__/a.ts",
            "src/__mocks__/fs.js",
            "src/testdata/a.json",
        ],
        true,
    );
    all(
        &[
            "src/latest.kt",
            "src/contest.rs",
            "src/attest/mod.rs",
            "docs/specification.md",
        ],
        false,
    );
}

#[test]
fn a_path_with_trailing_slashes_reads_its_last_segment() {
    assert!(is_test_path("a/b/user.test.ts///"));
}
