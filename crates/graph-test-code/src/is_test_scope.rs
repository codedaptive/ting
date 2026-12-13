//! `is_test_scope`: whether a qualified name sits inside a test scope; the fork's dead-code.ts `isTestScope`
//! (4fdda779).

/// The scope names that mark everything under them as test code.
const TEST_SCOPE_SEGMENTS: [&str; 6] = ["test", "tests", "__tests__", "spec", "specs", "testing"];

/// The scope separators: `.`, `:`, `/`, `\`, `#` and `>`. The fork splits on runs of them; splitting on each
/// one instead only adds empty segments, which match no test scope.
const SEPARATORS: &[char] = &['.', ':', '/', '\\', '#', '>'];

/// `qualified_name` has a whole segment, in any case, that names a test scope (`tests::helper`,
/// `Fixtures.Tests.Helper`); a segment that only contains one (`contest`, `testing_helper`) does not count.
pub fn is_test_scope(qualified_name: &str) -> bool {
    qualified_name
        .split(SEPARATORS)
        .any(|segment| TEST_SCOPE_SEGMENTS.contains(&segment.to_lowercase().as_str()))
}
