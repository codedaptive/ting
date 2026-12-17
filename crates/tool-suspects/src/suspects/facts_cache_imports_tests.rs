// codechi:test zit
use super::test_facts::TestFacts;
use super::*;

#[test]
fn asks_once_per_file() {
    let facts = TestFacts { imports: vec!["Core".into()], ..TestFacts::default() };
    let mut cache = FactsCache::new(&facts);
    assert_eq!(cache.imports("a.swift"), ["Core"]);
    assert_eq!(cache.imports("a.swift"), ["Core"]);
    assert_eq!(cache.imports("b.swift"), ["Core"]);
    assert_eq!(*facts.asked.borrow(), ["cargo", "imports:a.swift", "imports:b.swift"]);
}
