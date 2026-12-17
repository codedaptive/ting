// codechi:test zut
use std::collections::BTreeMap;
use super::merge_extension_counts::merge_extension_counts;

#[test]
fn merge_counts_by_extension_cases() {
    let cases: &[(&[(&str, usize)], &[(&str, usize)], &[(&str, usize)])] = &[
        (&[], &[], &[]),
        (&[], &[("rs", 2)], &[("rs", 2)]),
        (&[("rs", 2), ("ts", 1)], &[("rs", 3), ("py", 1)], &[("py", 1), ("rs", 5), ("ts", 1)]),
    ];
    let map = |rows: &[(&str, usize)]| -> BTreeMap<String, usize> {
        rows.iter().map(|(key, count)| (key.to_string(), *count)).collect()
    };
    let mut failures = Vec::new();
    for (initial, from, expected) in cases {
        let mut actual = map(initial);
        merge_extension_counts(&mut actual, map(from));
        if actual != map(expected) { failures.push(format!("{initial:?} + {from:?}: expected {expected:?}, got {actual:?}")); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
