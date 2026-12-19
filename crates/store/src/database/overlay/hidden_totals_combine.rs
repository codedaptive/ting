use std::collections::BTreeMap;

use super::hidden_totals::HiddenTotals;

impl HiddenTotals {
    pub(super) fn combine(&mut self, other: &Self, sign: i64) {
        accumulate(&mut self.nodes, &other.nodes, sign);
        accumulate(&mut self.edges, &other.edges, sign);
        accumulate(&mut self.files, &other.files, sign);
        accumulate(&mut self.parsed_files, &other.parsed_files, sign);
        accumulate(&mut self.parsed, &other.parsed, sign);
        self.pending += sign * other.pending;
    }
}

fn accumulate<K: Copy + Ord>(into: &mut BTreeMap<K, i64>, from: &BTreeMap<K, i64>, sign: i64) {
    for (&key, count) in from {
        let total = into.entry(key).or_default();
        *total += sign * count;
        if *total == 0 {
            into.remove(&key);
        }
    }
}
