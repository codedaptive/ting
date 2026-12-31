// codechi:test rit
use super::has_mark::{MAIN_ATTRIBUTE, RUST_TEST_ATTRIBUTE, SWIFT_TEST_ATTRIBUTE};

#[test]
fn rust_fallback_recognizes_test_paths_and_rstest_only_at_word_boundaries() {
    assert!(RUST_TEST_ATTRIBUTE.is_match("#[tokio::test]"));
    assert!(RUST_TEST_ATTRIBUTE.is_match("#[rstest]"));
    assert!(!RUST_TEST_ATTRIBUTE.is_match("#[testing]"));
}

#[test]
fn swift_test_fallback_requires_the_test_word_boundary() {
    assert!(SWIFT_TEST_ATTRIBUTE.is_match("@Test"));
    assert!(!SWIFT_TEST_ATTRIBUTE.is_match("@Testable"));
}

#[test]
fn swift_main_fallback_requires_the_main_word_boundary() {
    assert!(MAIN_ATTRIBUTE.is_match("@main"));
    assert!(!MAIN_ATTRIBUTE.is_match("@mainActor"));
}
