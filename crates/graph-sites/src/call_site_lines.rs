//! `call_site_lines`: the fork's `callSiteLines` (src/graph/call-sites.ts, 4fdda779).

use ::shared_model::Edge;

/// The lines `edges` sit on, ascending, once each. Missing and zero lines add none (fork #2909).
pub fn call_site_lines(edges: &[Edge]) -> Vec<u32> {
    let mut lines: Vec<u32> = edges.iter().filter_map(|edge| edge.line).filter(|&line| line > 0).collect();
    lines.sort_unstable();
    lines.dedup();
    lines
}
