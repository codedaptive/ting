//! `TEST_PATH`: what counts as a test file (fork shared/test-path.ts). Blast splits test dependents out of its
//! modules with it, and orphans is to exclude symbols declared in a test file with it.

use std::sync::LazyLock;

use regex::Regex;

/// Keep the narrower blast and orphan path rules for files without a declaration.
pub fn is_test_path(path: &str) -> bool {
    ::shared::is_declared_test(path) || TEST_PATH.is_match(path)
}

/// Test directories (`test`, `tests`, `spec`, `specs`, `__tests__`), `.test`/`.spec` JS/TS files, and
/// Go/Python/Ruby `_test` files, matched ASCII case-insensitively as the fork's `/i` does.
pub static TEST_PATH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i-u)(^|/)(tests?|specs?|__tests__)/|\.(test|spec)\.[cm]?[jt]sx?$|_test\.(go|py|rb)$",
    )
    .unwrap_or_else(|err| panic!("invalid test path regex: {err}"))
});
