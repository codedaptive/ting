//! `is_test_path`: the fork's `isTestPath` (query-utils.ts:347-431). Shared because the search scorers (tools) and the
//! method-call strategies and visibility rules (resolve) both read it.

use std::sync::OnceLock;

use regex::Regex;

use super::posix_basename;

/// Whether `file_path` names a test suite, by the file-name and directory conventions of every ecosystem: the narrow
/// half of the fork's `isTestFile` (an example, a benchmark or a fixture is not a test).
///
/// File names: `test_*`, `test.*`, `*[._-]test(s)|unittest(s)|spec(s).<ext>`, or a capital-led `*Test`, `Tests`,
/// `TestCase`, `Tester`, `Spec`, `Specs` before the extension (so `latest.kt` is not one). Directories: `test(s)`,
/// `__tests__`, `spec(s)`, `testlib`, `testing`, `e2e`, a capital-led `*Test(s)/`/`*Spec/` source set, test-support
/// modules and doubles (`*-test(s|ing)`, `testdata`, `testutil(s)`, `test-util(s)`, `fake(s)`, `mock(s)`,
/// `__mocks__`, `stubs`) and unit-test trees (`unittests`, `*_unittest(s)`), but not a bare `unittest/`.
pub fn is_test_path(file_path: &str) -> bool {
    if crate::is_declared_test(file_path) {
        return true;
    }
    let lower = file_path.to_lowercase();
    let file_name = posix_basename(file_path);
    let lower_name = file_name.to_lowercase();
    let re = patterns();
    if lower_name.starts_with("test_")
        || lower_name.starts_with("test.")
        || re.separated_suffix.is_match(&lower_name)
        || re.camel_suffix.is_match(file_name)
    {
        return true;
    }
    const DIRS: [&str; 8] = [
        "/tests/",
        "/test/",
        "/__tests__/",
        "/spec/",
        "/specs/",
        "/testlib/",
        "/testing/",
        "/e2e/",
    ];
    const STARTS: [&str; 5] = ["test/", "tests/", "spec/", "specs/", "e2e/"];
    DIRS.iter().any(|d| lower.contains(d))
        || STARTS.iter().any(|s| lower.starts_with(s))
        || re.camel_source_set.is_match(file_path)
        || re.support_module.is_match(&lower)
        || re.unit_test_tree.is_match(&lower)
}

struct Patterns {
    separated_suffix: Regex,
    camel_suffix: Regex,
    camel_source_set: Regex,
    support_module: Regex,
    unit_test_tree: Regex,
}

/// The fork's regexes, `\w` written as the ASCII class it is in JavaScript.
fn patterns() -> &'static Patterns {
    static PATTERNS: OnceLock<Patterns> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let re = |p: &str| Regex::new(p).expect("valid regex");
        Patterns {
            separated_suffix: re(r"[._-](test|tests|unittest|unittests|spec|specs)\.[a-z0-9]+$"),
            camel_suffix: re(r"(?:Test|Tests|TestCase|Tester|Spec|Specs)\.[A-Za-z0-9]+$"),
            camel_source_set: re(r"(?:^|/)[A-Za-z0-9]*(?:Test|Tests|Spec)/"),
            support_module: re(concat!(
                r"(?:^|/)(?:[A-Za-z0-9_.]+[-_]test(?:s|ing)?|testdata|testutils?|test[-_]utils?",
                r"|fakes?|mocks?|__mocks__|stubs)/"
            )),
            unit_test_tree: re(r"(?:^|/)(?:unittests|[A-Za-z0-9_.]+[-_]unittests?)/"),
        }
    })
}
