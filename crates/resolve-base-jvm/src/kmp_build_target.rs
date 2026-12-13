//! `kmp_build_target`: what a Kotlin Multiplatform source set builds for (fork `kmpBuildTarget`,
//! `import-resolver.ts:2755-2758`).

/// Test source sets of a target, named `<target><kind>Test` (`androidUnitTest`, `androidInstrumentedTest`).
const TEST_KINDS: [&str; 4] = ["Unit", "Instrumented", "Device", "Host"];

/// What a source set builds for: `android` of `androidMain` and `androidUnitTest`, `common` of `commonTest`,
/// `iosArm64` of `iosArm64Main`. A name with neither suffix is its own target.
pub(crate) fn kmp_build_target(set: &str) -> &str {
    if let Some(target) = set.strip_suffix("Main") {
        return target;
    }
    let Some(stem) = set.strip_suffix("Test") else {
        return set;
    };
    TEST_KINDS
        .iter()
        .find_map(|kind| stem.strip_suffix(kind))
        .unwrap_or(stem)
}
