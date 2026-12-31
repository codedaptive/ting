// codechi:test zut
use super::should_engage_adaptively::should_engage_adaptively;

#[test]
fn adaptive_engagement_requires_both_inclusive_thresholds() {
    for (ms, remaining, expected) in [
        (399, 19_999, false), (400, 19_999, false), (399, 20_000, false),
        (400, 20_000, true), (401, 20_001, true), (0, usize::MAX, false),
    ] {
        assert_eq!(should_engage_adaptively(ms, remaining), expected, "{ms} ms, {remaining} refs");
    }
}
