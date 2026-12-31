// codechi:test zit
//! `is_test_file`: the fork's `__tests__/is-test-file.test.ts` (isTestFile, and isTestPath on the paths both read the
//! same way; `crate::is_test_path` has its own cases).

use crate::is_test_path;
use crate::is_test_file;

fn flagged(paths: &[&str], expected: bool) {
    for p in paths {
        assert_eq!(is_test_file(p), expected, "{p}");
    }
}

#[test]
fn flags_test_support_modules_and_doubles_by_directory_name() {
    flagged(
        &[
            "core/data-test/src/main/kotlin/com/example/FakeUserDataRepository.kt",
            "core/datastore-test/src/main/kotlin/com/example/InMemoryDataStore.kt",
            "core/testing/src/main/kotlin/com/example/TestUserDataRepository.kt",
            "pkg/testdata/fixture.go",
            "src/__mocks__/api.ts",
            "internal/testutil/helpers.go",
        ],
        true,
    );
}

#[test]
fn only_the_layout_above_src_names_a_non_production_directory() {
    flagged(
        &[
            "core/data/src/main/kotlin/com/google/samples/apps/nowinandroid/core/data/SyncUtilities.kt",
            "feature/foryou/impl/src/main/kotlin/com/google/samples/apps/ForYouViewModel.kt",
            "src/samples/demo.ts",
        ],
        false,
    );
    flagged(
        &[
            "examples/basic/src/index.ts",
            "packages/x/examples/basic.ts",
            "benchmarks/run.py",
        ],
        true,
    );
}

#[test]
fn flags_kotlin_and_swift_tests() {
    flagged(
        &[
            "okhttp/src/jvmTest/kotlin/okhttp3/CallTest.kt",
            "okhttp/src/commonTest/kotlin/okhttp3/CompressionInterceptorTest.kt",
            "app/src/androidTest/java/com/example/FooTest.kt",
            "module/src/integrationTest/kotlin/BarSpec.kt",
            "Tests/SessionTests.swift",
            "Sources/FooTest.swift",
        ],
        true,
    );
}

#[test]
fn still_flags_the_older_conventions() {
    flagged(
        &[
            "foo/test_bar.py",
            "pkg/bar_test.go",
            "src/foo.test.ts",
            "src/foo.spec.ts",
            "com/example/FooTest.java",
            "com/example/FooTestCase.java",
            "project/__tests__/foo.ts",
            "project/tests/foo.rb",
        ],
        true,
    );
}

#[test]
fn does_not_flag_production_files_that_merely_contain_test() {
    flagged(
        &[
            "src/latest/loader.kt",
            "lib/manifest.kt",
            "okhttp/src/jvmMain/kotlin/okhttp3/internal/connection/RealCall.kt",
            "src/contestEntry.ts",
            "pkg/greatest.go",
            "src/flask/app.py",
            "src/vs/workbench/api/common/extensionHostMain.ts",
            "okhttp/src/commonJvmAndroid/kotlin/okhttp3/OkHttpClient.kt",
            "cmd/promtool/unittest.go",
        ],
        false,
    );
}

/// `is_test_path` and `is_test_file` both give `expected` for every path in `paths`.
fn both(paths: &[&str], expected: bool) {
    for p in paths {
        assert_eq!(is_test_path(p), expected, "is_test_path {p}");
        assert_eq!(is_test_file(p), expected, "is_test_file {p}");
    }
}

#[test]
fn flags_googles_unittest_named_files() {
    both(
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
    both(&["cmd/promtool/unittest.go", "Lib/unittest/case.py"], false);
}

#[test]
fn flags_everything_in_a_unittests_or_foo_unittest_directory() {
    both(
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
    both(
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
fn an_example_is_no_test_path_but_is_a_test_file() {
    assert!(!is_test_path("examples/basic/src/index.ts"));
    assert!(is_test_file("examples/basic/src/index.ts"));
}
