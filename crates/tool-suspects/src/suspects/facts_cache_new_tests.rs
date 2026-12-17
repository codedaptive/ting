// codechi:test zit
use super::test_facts::TestFacts;
use super::*;

#[test]
fn reads_the_crate_map_once_into_members() {
    let facts = TestFacts { members: vec![("my-crate".into(), "./crates/my".into())], ..TestFacts::default() };
    let cache = FactsCache::new(&facts);
    assert_eq!(cache.members, [CargoMember { dir: "crates/my".into(), name: "my_crate".into() }]);
    assert_eq!(*facts.asked.borrow(), ["cargo"]);
}
