// codechi:test zit
use super::*;
use crate::explore::diagnostics::get_explore_output_budget;
fn candidate(path: &str, score: f64) -> ExploreAllocationCandidate {
    ExploreAllocationCandidate {
        path: path.into(),
        score,
        worth: 1.0,
        spine: false,
        pinned: false,
        named: false,
    }
}
#[test]
fn cliffs_free_slots_before_the_ranked_max_files_limit() {
    let a = allocate_explore_budget(
        &[
            candidate("head", 100.0),
            candidate("weak", 1.0),
            candidate("tail", 20.0),
        ],
        get_explore_output_budget(1),
        2,
    );
    assert_eq!(
        a.allowances
            .iter()
            .map(|(p, _)| p.as_str())
            .collect::<Vec<_>>(),
        ["head", "tail"]
    );
    assert_eq!(a.cliffed, ["weak"]);
    assert!(a.allowances.iter().map(|(_, n)| n).sum::<usize>() <= a.pool);
}
#[test]
fn named_files_are_not_limited_by_the_ordinary_seventy_percent_valve() {
    let mut c = candidate("named", 100.0);
    c.named = true;
    let budget = get_explore_output_budget(1);
    let a = allocate_explore_budget(&[c], budget, 1);
    assert_eq!(
        a.reserved("named"),
        Some(budget.max_output_chars - ALLOCATION_POLICY.file_overhead)
    );
}
#[test]
fn pinned_zero_evidence_is_admitted_and_retains_input_order() {
    let mut p = candidate("pinned", 0.0);
    p.pinned = true;
    let a = allocate_explore_budget(
        &[p, candidate("head", 100.0)],
        get_explore_output_budget(1),
        2,
    );
    assert_eq!(a.allowances[0].0, "pinned");
    assert!(a.reserved("pinned").unwrap() > 0);
}
