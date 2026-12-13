//! The named seeder's narrow test/fixture guard, distinct from the broad ranking penalty.
pub(crate) fn is_seed_test_path(path: &str) -> bool {
    let lower = path.to_lowercase();
    let mut parts = lower.split('/').collect::<Vec<_>>();
    let file = parts.pop().unwrap_or("");
    parts.iter().any(|s| {
        matches!(
            *s,
            "test"
                | "tests"
                | "spec"
                | "specs"
                | "__tests__"
                | "testdata"
                | "mock"
                | "mocks"
                | "fixture"
                | "fixtures"
        )
    }) || file.rsplit_once('.').is_some_and(|(stem, ext)| {
        !ext.is_empty()
            && ext.bytes().all(|c| c.is_ascii_lowercase())
            && (stem.ends_with(".test") || stem.ends_with(".spec"))
    })
}
