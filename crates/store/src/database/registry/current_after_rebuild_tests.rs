// codechi:test zut
use super::current_after_rebuild::current_after_rebuild;
use super::rebuild_candidate::RebuildCandidate;

#[test]
fn current_after_rebuild_cases() {
    for (case, rows, current, discard) in [
        ("empty", vec![], None, vec![]),
        ("none qualify", vec![(8, false, true), (3, true, false), (2, false, false)], None, vec![2, 8]),
        ("highest eligible", vec![(5, true, false), (4, true, true), (2, true, true)], Some(4), vec![]),
        ("grace below current", vec![(1, false, false), (3, true, true), (4, false, true)], Some(3), vec![4]),
    ] {
        let candidates: Vec<_> = rows.into_iter().map(|(generation, finished, pins_adopted)| {
            RebuildCandidate { generation, finished, pins_adopted }
        }).collect();
        let choice = current_after_rebuild(&candidates);
        assert_eq!((choice.current, choice.discard), (current, discard), "{case}");
    }
}
