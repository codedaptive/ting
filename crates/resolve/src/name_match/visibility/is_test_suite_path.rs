//! `is_test_suite_path`: is a file part of a test suite, which the program it tests does not link?

use std::sync::OnceLock;

use regex::Regex;

use ::shared::is_test_path;
use ::shared::posix_basename;

struct Patterns {
    suffix: Regex,
    camel_file: Regex,
    suite_dir: Regex,
    camel_dir: Regex,
}

/// The fork's regexes, `\w` written as the ASCII class it is in JavaScript.
fn patterns() -> &'static Patterns {
    static PATTERNS: OnceLock<Patterns> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let re = |p: &str| Regex::new(p).expect("valid regex");
        Patterns {
            suffix: re(r"[._-](?:test|tests|unittest|unittests)\.[a-z0-9]+$|[._](?:spec|specs)\.[a-z0-9]+$"),
            camel_file: re(r"(?:Test|Tests|TestCase)\.(?:java|kt|kts|swift|cs|scala|groovy|m|mm|vb|fs)$"),
            suite_dir: re(
                r"(?:^|/)(?:tests?|__tests__|specs?|e2e|unittests|[A-Za-z0-9_.]+[-_]unittests?)/",
            ),
            camel_dir: re(r"(?:^|/)[A-Za-z0-9]*(?:Test|Tests|Spec)/"),
        }
    })
}

/// Whether `file_path` is a test suite (fork `isTestSuitePath`): a test path (`is_test_path`) that is a suite's file
/// (`test_*`, `*.test.ts`, `*_unittest.cc`, `*.spec.js`, `FooTest.kt`, `conftest.py`) or sits in a suite's directory
/// (`test/`, `__tests__/`, `spec/`, `e2e/`, `unittests/`, `foo_unittest/`, a `src/test/`-style `*Test/` source set).
/// Test support a project ships (`testing/`, `fakes/`, a `*-test` module) is a test path but no suite: its own code
/// may use it. A `…Spec.java` alone is no test (okhttp's `ConnectionSpec`), nor a `useTests.ts` hook.
pub(crate) fn is_test_suite_path(file_path: &str) -> bool {
    if ::shared::is_declared_test(file_path) {
        return true;
    }
    if !is_test_path(file_path) {
        return false;
    }
    let re = patterns();
    let original = posix_basename(file_path);
    let name = original.to_lowercase();
    let lower = file_path.to_lowercase();
    name.starts_with("test_")
        || re.suffix.is_match(&name)
        || re.camel_file.is_match(original)
        || name == "conftest.py"
        || re.suite_dir.is_match(&lower)
        || re.camel_dir.is_match(file_path)
}
