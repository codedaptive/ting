// codechi:test zit
use super::test_facts::TestFacts;
use super::*;

#[test]
fn asks_once_per_language_and_name() {
    let facts = TestFacts { definitions: 7, ..TestFacts::default() };
    let mut cache = FactsCache::new(&facts);
    assert_eq!(cache.definitions("f", "rust"), 7);
    assert_eq!(cache.definitions("f", "rust"), 7);
    assert_eq!(cache.definitions("f", "swift"), 7);
    assert_eq!(*facts.asked.borrow(), ["cargo", "defs:rust:f", "defs:swift:f"]);
}
