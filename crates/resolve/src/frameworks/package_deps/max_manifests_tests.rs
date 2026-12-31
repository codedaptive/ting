// codechi:test zut
use super::max_manifests::MAX_MANIFESTS;

// Fork frameworks/package-deps.ts:15: `MAX_MANIFESTS = 24`.
#[test]
fn zut_at_most_twenty_four_nested_manifests() {
    assert_eq!(MAX_MANIFESTS, 24);
}
