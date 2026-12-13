//! Split the envelope before rendering; cliff before maxFiles so a skipped file frees a real slot.
use crate::{ExploreAllocation, ExploreAllocationCandidate, ALLOCATION_POLICY};
use std::collections::HashSet;
use tool_explore_diagnostics::ExploreOutputBudget;
pub fn allocate_explore_budget(
    candidates: &[ExploreAllocationCandidate],
    budget: ExploreOutputBudget,
    max_files: usize,
) -> ExploreAllocation {
    if candidates.is_empty() {
        return ExploreAllocation::default();
    }
    let a = &ALLOCATION_POLICY;
    let raw = candidates
        .iter()
        .map(|c| {
            let w = c.score.max(0.0) * c.worth.clamp(0.0, 1.0) * if c.spine { a.spine_weight_boost } else { 1.0 };
            if w.is_finite() {
                w
            } else {
                0.0
            }
        })
        .collect::<Vec<_>>();
    let top_raw = raw.iter().copied().fold(0.0, f64::max);
    let weights = candidates
        .iter()
        .zip(raw)
        .map(|(c, w)| if c.pinned { w.max(top_raw).max(1.0) } else { w })
        .collect::<Vec<_>>();
    let top = weights.iter().copied().fold(0.0, f64::max);
    if top <= 0.0 {
        return ExploreAllocation::default();
    }
    let cliff_at = (top * a.cliff_fraction).min(a.cliff_max);
    let mut cliffed = Vec::new();
    let mut admitted = Vec::new();
    for (i, c) in candidates.iter().enumerate() {
        if !c.spine && !c.pinned && weights[i] < cliff_at {
            cliffed.push(c.path.clone());
        } else {
            admitted.push(i);
        }
    }
    if admitted.is_empty() {
        admitted.push(0);
        cliffed.retain(|p| p != &candidates[0].path);
    }
    for &i in admitted.iter().skip(max_files) {
        cliffed.push(candidates[i].path.clone());
    }
    admitted.truncate(max_files);
    let affordable = (budget.max_output_chars / (a.min_chars + a.file_overhead)).max(1);
    if admitted.len() > affordable {
        let mut by_weight = admitted.clone();
        by_weight.sort_by(|&i, &j| weights[j].total_cmp(&weights[i]));
        let mut keep = by_weight.into_iter().take(affordable).collect::<HashSet<_>>();
        for &i in &admitted {
            if candidates[i].spine || candidates[i].pinned {
                keep.insert(i);
            }
        }
        admitted.retain(|i| {
            if keep.contains(i) {
                true
            } else {
                cliffed.push(candidates[*i].path.clone());
                false
            }
        });
    }
    let pool = budget.max_output_chars.saturating_sub(a.file_overhead * admitted.len());
    let total: f64 = admitted.iter().map(|&i| weights[i]).sum();
    let mut out = ExploreAllocation { allowances: Vec::new(), cliffed, cliff_at, pool };
    if total <= 0.0 || admitted.is_empty() {
        return out;
    }
    let ceiling = (budget.max_output_chars as f64 * a.max_share).round() as usize;
    let floors = pool.min(a.min_chars * admitted.len());
    let remainder = pool - floors;
    for &i in &admitted {
        let c = &candidates[i];
        let share = floors / admitted.len() + (remainder as f64 * weights[i] / total).floor() as usize;
        out.allowances.push((c.path.clone(), if c.named || c.pinned { share } else { share.min(ceiling) }));
    }
    out
}
