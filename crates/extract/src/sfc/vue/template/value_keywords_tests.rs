// codechi:test zit
use super::JS_KEYWORDS;
use super::VALUE_KEYWORDS;

#[test]
fn every_value_keyword_is_a_keyword() {
    assert!(VALUE_KEYWORDS.iter().all(|k| JS_KEYWORDS.contains(k)));
}
