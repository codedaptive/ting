use std::collections::BTreeSet;

use super::retryable_candidate::RetryableCandidate;
use super::retryable_eligible_ids::retryable_eligible_ids;
use crate::database::test_store::reference;
use crate::ReferenceKey;

fn candidate(row_id: i64, name: &str, tail: &str, member: &str, module: bool) -> RetryableCandidate {
    RetryableCandidate {
        row_id,
        key: ReferenceKey::from(&reference("s", name, "s.ts")),
        name_tail: tail.into(),
        member_tail: member.into(),
        module_parked: module,
        matched: BTreeSet::new(),
    }
}

#[test]
fn merged_populations_and_single_index_use_the_same_ceilings() {
    let base = [
        candidate(1, "a.hot", "hot", "hot", false),
        candidate(2, "a.get", "get", "get", false),
        candidate(3, "util.get", "module:m", "get", true),
        candidate(4, "get", "module:n", "get", true),
        candidate(5, "unused", "unused", "unused", false),
    ];
    let overlay = [
        candidate(6, "b.hot", "hot", "hot", false),
        candidate(7, "util.other", "module:m", "other", true),
        candidate(8, "util/other", "module:q", "util/other", true),
    ];
    let all = [base.as_slice(), overlay.as_slice()].concat();
    for (name, ceiling, modules, left, right) in [
        ("hot", 1, 9, vec![], vec![]),
        ("hot", 2, 0, vec![1], vec![6]),
        ("get", 1, 0, vec![4], vec![]),
        ("get", 2, 0, vec![2, 3, 4], vec![]),
        ("module:m", 0, 2, vec![3], vec![7]),
        ("module:m", 9, 1, vec![], vec![]),
        ("util.get", 1, 0, vec![3], vec![]),
        ("util", 1, 9, vec![], vec![]),
        ("util", 2, 0, vec![3], vec![7]),
        ("missing", 9, 9, vec![], vec![]),
    ] {
        let names = [name, name];
        let merged: BTreeSet<_> = left.iter().chain(&right).copied().collect();
        let expected = (left.into_iter().collect(), right.into_iter().collect());
        assert_eq!(retryable_eligible_ids(&base, &overlay, &names, ceiling, modules), expected, "{name}");
        assert_eq!(retryable_eligible_ids(&all, &[], &names, ceiling, modules), (merged, BTreeSet::new()), "{name}");
    }
}
