// codechi:test zut
//! `kept_target_names`: the fork's ceiling, its dropped zero-count names and its chunked order.

use std::collections::BTreeMap;

use crate::database::reads::kept_target_names::kept_target_names;

#[test]
fn keeps_names_with_a_count_at_most_the_ceiling_sorted() {
    let counts = BTreeMap::from([("b", 2), ("a", 1), ("c", 3)]);
    assert_eq!(
        kept_target_names(&["c", "b", "a", "b", "z"], &counts, 2),
        ["a", "b"]
    );
}

#[test]
fn a_name_with_no_counted_edge_is_dropped() {
    let counts = BTreeMap::from([("a", 1)]);
    assert_eq!(kept_target_names(&["a", "b"], &counts, 500), ["a"]);
}

#[test]
fn past_500_names_the_order_follows_the_forks_chunks() {
    // 501 names: the first chunk is n000..n499 minus n000 (dropped), the second the single name a.
    let names: Vec<String> = (0..500).map(|i| format!("n{i:03}")).collect();
    let mut all: Vec<&str> = names.iter().map(String::as_str).collect();
    all.push("a");
    let counts: BTreeMap<&str, usize> = all
        .iter()
        .filter(|n| **n != "n000")
        .map(|n| (*n, 1))
        .collect();
    let order = kept_target_names(&all, &counts, 500);
    // Kept: n001..n499 (499 names) then a; re-chunked, the first chunk n001..n499 + a sorts a first.
    assert_eq!(order.len(), 500);
    assert_eq!(order[0], "a");
    assert_eq!(order[1], "n001");
    // With n000 kept, a falls in the second chunk and comes last.
    let counts: BTreeMap<&str, usize> = all.iter().map(|n| (*n, 1)).collect();
    let order = kept_target_names(&all, &counts, 500);
    assert_eq!(order.last().map(String::as_str), Some("a"));
}
