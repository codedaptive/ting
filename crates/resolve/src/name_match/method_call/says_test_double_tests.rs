// codechi:test zut
//! Words that name a test double.

use super::says_test_double::says_test_double;

#[test]
fn a_whole_word_any_case() {
    assert!(says_test_double("Mocked Response"));
    assert!(says_test_double("Fake HTTP Response"));
    assert!(says_test_double("spy"));
    assert!(!says_test_double("Mockingbird"));
    assert!(!says_test_double("Stubborn Store"));
    assert!(!says_test_double("Fake_store"));
}
