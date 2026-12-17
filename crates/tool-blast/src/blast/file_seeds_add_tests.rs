// codechi:test zit
use super::file_seeds::FileSeeds;
use crate::test_support::node;

#[test]
fn new_ids_are_appended_in_order() {
    let mut seeds = FileSeeds::default();
    seeds.add(node("b", "a.rs", "function", "L1-L2"));
    seeds.add(node("a", "a.rs", "function", "L3-L4"));
    let ids: Vec<&str> = seeds.symbols.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["b", "a"]);
    assert!(!seeds.file);
}

#[test]
fn a_known_id_keeps_its_place_and_takes_the_new_value() {
    let mut seeds = FileSeeds::default();
    seeds.add(node("a", "a.rs", "function", "L1-L2"));
    seeds.add(node("b", "a.rs", "function", "L3-L4"));
    seeds.add(node("a", "a.rs", "method", "L5-L6"));
    let got: Vec<(&str, &str)> = seeds
        .symbols
        .iter()
        .map(|n| (n.id.as_str(), n.kind.as_str()))
        .collect();
    assert_eq!(got, [("a", "method"), ("b", "function")]);
}
