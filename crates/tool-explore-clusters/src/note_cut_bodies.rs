//! A cut body names its missing line range, paid only by expendable lines of that same part.
use crate::{ClusterPlan, ExploreCluster};
use tool_explore_notes::elided_body_note;
use tool_explore_source::{SourcePart, MIN_WINDOW_LINES};
pub(crate) fn note_cut_bodies(
    plan: &ClusterPlan<'_>,
    parts: &[SourcePart],
    original: &[SourcePart],
    c: &ExploreCluster,
    focus: &[u32],
) -> Vec<SourcePart> {
    parts
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let Some(raw) = plan.view.render(p.range) else {
                return p.clone();
            };
            let had_note = p.text.starts_with(&raw.text) && p.text.len() > raw.text.len();
            let new_cut = original.iter().any(|s| s.range.start <= p.range.start && p.range.end < s.range.end);
            if !new_cut && !had_note {
                return p.clone();
            }
            let host = c
                .members
                .iter()
                .filter(|m| m.definition && m.start <= p.range.end && m.end > p.range.end)
                .min_by_key(|m| m.end - m.start);
            let Some(host) = host else {
                return p.clone();
            };
            let hole_end =
                host.end.min(parts.get(i + 1).map_or(u32::MAX, |next| next.range.start.saturating_sub(1)));
            let mut lowest = p.range.start.saturating_add(MIN_WINDOW_LINES as u32 - 1).max(host.start);
            for &line in focus {
                if line >= p.range.start && line <= p.range.end {
                    lowest = lowest.max(line);
                }
            }
            for m in &c.members {
                if m.definition && m.start >= p.range.start && m.end <= p.range.end {
                    lowest = lowest.max(m.end);
                }
            }
            if lowest > p.range.end {
                return p.clone();
            }
            for end in (lowest..=p.range.end).rev() {
                let range = tool_explore_session::ExploreLineRange { start: p.range.start, end };
                let Some(mut part) = plan.view.render(range) else {
                    continue;
                };
                if hole_end > end {
                    part.text.push_str(&elided_body_note(&plan.path, &host.name, end + 1, hole_end));
                }
                if ::search::search::js_length(&part.text) <= ::search::search::js_length(&p.text) {
                    return part;
                }
            }
            p.clone()
        })
        .collect()
}
