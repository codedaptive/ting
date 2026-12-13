//! `is_test_file`: the fork's `isTestFile` and `matchesNonProductionDir` (query-utils.ts:347-431), from the
//! fork's `src/tools/search/scoring`. In shared because search ranking, explore and graph's `is_test_code` (tools)
//! and the dominant-file filter (store) read it.

use super::is_test_path;

/// Non-production directory names: examples, samples, benchmarks, fixtures, demos.
const NON_PRODUCTION_DIRS: [&str; 11] = [
    "integration",
    "sample",
    "samples",
    "example",
    "examples",
    "fixture",
    "fixtures",
    "benchmark",
    "benchmarks",
    "demo",
    "demos",
];

/// Whether `file_path` is anything but production code, the wide reading search ranking wants: a test
/// (`is_test_path`) or a file under a non-production directory.
pub fn is_test_file(file_path: &str) -> bool {
    is_test_path(file_path) || matches_non_production_dir(&file_path.to_lowercase())
}

/// Whether the project layout above the first `/src/` (the whole path when there is none, nothing when the path
/// starts with `src/`) has a non-production directory: `com/google/samples/` below `src/` is a package path, not
/// a sample.
fn matches_non_production_dir(lower_path: &str) -> bool {
    let scope = match lower_path.find("/src/") {
        Some(src) => &lower_path[..src + 1],
        None if lower_path.starts_with("src/") => "",
        None => lower_path,
    };
    NON_PRODUCTION_DIRS
        .iter()
        .any(|dir| scope.contains(&format!("/{dir}/")) || scope.starts_with(&format!("{dir}/")))
}
