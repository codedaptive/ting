//! A cluster's incidental context cannot spend the protected definitions owed to clusters below it.
const GAP: usize = tool_explore_source::BARE_GAP_MARKER.len();
use crate::{parts_of_members, render_cluster, rendered_members_cost, ClusterPlan, EXACT_IMPORTANCE};
use search::search::js_length;
use tool_explore_budget::{FileBudget, ALLOCATION_POLICY};
use tool_explore_parts::{bare_section_text, dedupe_source_parts, ClusterRender};
pub(crate) fn select_source_clusters(plan: &ClusterPlan<'_>, budget: &FileBudget) -> Vec<(usize, ClusterRender)> {
    let mut ranked = (0..plan.clusters.len()).collect::<Vec<_>>();
    ranked.sort_by(|&i, &j| {
        let (a, b) = (&plan.clusters[i], &plan.clusters[j]);
        (b.max_importance >= EXACT_IMPORTANCE)
            .cmp(&(a.max_importance >= EXACT_IMPORTANCE))
            .then(b.has_spine.cmp(&a.has_spine))
            .then(b.max_importance.total_cmp(&a.max_importance))
            .then(
                (b.score / f64::from(b.end - b.start + 1)).total_cmp(&(a.score / f64::from(a.end - a.start + 1))),
            )
            .then(b.score.total_cmp(&a.score))
            .then((a.end - a.start).cmp(&(b.end - b.start)))
    });
    let file_budget = budget.allowance.min(budget.funded);
    let spine_ceiling =
        ((budget.rule_allowance as f64 * 1.5).round() as usize).max(budget.allowance).min(budget.funded);
    let mut owed = vec![0usize; ranked.len() + 1];
    for p in (0..ranked.len()).rev() {
        let c = &plan.clusters[ranked[p]];
        let core = c.members.iter().filter(|m| m.importance >= 9.0 || m.spine).cloned().collect::<Vec<_>>();
        let cost = if core.is_empty() {
            0
        } else {
            js_length(&bare_section_text(
                &dedupe_source_parts(&plan.view, &parts_of_members(plan, &core), &plan.served).parts,
            )) + GAP
        };
        owed[p] = owed[p + 1].saturating_add(cost);
    }
    let exact = ranked
        .iter()
        .map(|&i| {
            let core = plan.clusters[i]
                .members
                .iter()
                .filter(|m| m.importance >= EXACT_IMPORTANCE)
                .cloned()
                .collect::<Vec<_>>();
            rendered_members_cost(plan, &core)
        })
        .collect::<Vec<_>>();
    let mut selected = Vec::new();
    let mut projected = 0usize;
    for (p, &i) in ranked.iter().enumerate() {
        let c = &plan.clusters[i];
        let cap = if c.has_spine || c.max_importance >= EXACT_IMPORTANCE { spine_ceiling } else { file_budget };
        let ceiling = cap.max(spine_ceiling);
        let owed_exact = if c.max_importance < EXACT_IMPORTANCE {
            0
        } else {
            ranked
                .iter()
                .enumerate()
                .skip(p + 1)
                .filter(|(_, j)| plan.clusters[**j].max_importance >= EXACT_IMPORTANCE)
                .map(|(j, _)| exact[j] + GAP)
                .sum()
        };
        let hold = |room: usize| {
            if owed_exact > 0 {
                room.min(exact[p].max(room.saturating_sub(owed_exact)))
            } else {
                room
            }
        };
        let first = selected.is_empty();
        let room = if first { hold(cap) } else { hold(cap.saturating_sub(projected).saturating_sub(GAP)) };
        if !first && room < ALLOCATION_POLICY.min_chars {
            continue;
        }
        let spent = projected + if first { 0 } else { GAP };
        let incidental = if owed[p + 1] > 0 {
            Some(room.min(file_budget.saturating_sub(spent)).saturating_sub(owed[p + 1]))
        } else {
            None
        };
        let result =
            render_cluster(plan, c, room, if first && owed_exact == 0 { ceiling } else { room }, incidental);
        let cost = js_length(&bare_section_text(&result.parts));
        if !first && (cost == 0 || projected.saturating_add(cost).saturating_add(GAP) > cap) {
            continue;
        }
        projected += cost + if first { 0 } else { GAP };
        selected.push((i, result));
    }
    selected.sort_by_key(|(i, _)| *i);
    selected
}
