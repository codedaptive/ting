// codechi:test zut
//! Run ids are distinct and never 0.

use std::collections::HashSet;

use super::next_run_id::next_run_id;

#[test]
fn run_ids_are_distinct_and_never_zero() {
    let ids: Vec<u64> = (0..64).map(|_| next_run_id()).collect();
    assert!(!ids.contains(&0));
    assert_eq!(ids.iter().collect::<HashSet<_>>().len(), 64);
}
