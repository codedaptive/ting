//! Sorts a source file into production, test or build code by its path.
use super::Scope;

/// The scope of the file at repo-relative `path`. Build: a file named build.rs, or a file under a crate-root `build/`
/// folder (`crates/<c>/build/...`, which a build.rs includes by `#[path]`). Test: a `tests` folder, a
/// `test_support` or `test-support` folder, a file named `*_tests.rs`, test_repo.rs, test_support.rs or
/// `*_test_support.rs`. Anything else is Production.
pub fn site_scope(path: &str) -> Scope {
    let segments: Vec<&str> = path.split('/').collect();
    let name = segments.last().copied().unwrap_or_default();
    if name == "build.rs" || matches!(segments.as_slice(), ["crates", _, "build", _, ..]) {
        return Scope::Build;
    }
    let test_folder = segments.iter().any(|s| matches!(*s, "tests" | "test_support" | "test-support"));
    let test_file = name.ends_with("_tests.rs")
        || name.ends_with("_test_support.rs")
        || matches!(name, "test_repo.rs" | "test_support.rs");
    if test_folder || test_file {
        Scope::Test
    } else {
        Scope::Production
    }
}
