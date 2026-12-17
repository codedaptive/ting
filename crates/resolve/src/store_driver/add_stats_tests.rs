// codechi:test rit
//! `add_stats`: totals add up and `by_method` merges key by key.

use std::collections::BTreeMap;

use super::add_stats::add_stats;
use ::resolve_base::types::ResolutionStats;

fn stats(total: usize, resolved: usize, methods: &[(&str, usize)]) -> ResolutionStats {
    ResolutionStats {
        total,
        resolved,
        unresolved: total - resolved,
        by_method: methods.iter().map(|(m, n)| (m.to_string(), *n)).collect(),
    }
}

#[test]
fn adds_totals_and_merges_methods() {
    let mut total = stats(3, 2, &[("exact-match", 2)]);
    add_stats(
        &mut total,
        &stats(4, 3, &[("exact-match", 1), ("import", 2)]),
    );
    let methods: BTreeMap<String, usize> =
        [("exact-match".to_string(), 3), ("import".to_string(), 2)].into();
    assert_eq!(
        total,
        ResolutionStats {
            total: 7,
            resolved: 5,
            unresolved: 2,
            by_method: methods
        }
    );
}
