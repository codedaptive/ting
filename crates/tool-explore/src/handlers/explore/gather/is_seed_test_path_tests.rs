// codechi:test zut
use super::*;
#[test]
fn named_seed_filter_is_narrower_than_the_rankers_example_filter() {
    assert!(is_seed_test_path("src/__tests__/alpha.ts"));
    assert!(is_seed_test_path("src/alpha.test.ts"));
    assert!(!is_seed_test_path("examples/alpha.ts"));
    assert!(!is_seed_test_path("src/testing.ts"));
}
