//! `format_call_site_lines`: the fork's `formatCallSiteLines` (src/graph/call-sites.ts, 4fdda779).

/// `9, 10, 14`, or past `max` lines `9, 10, 14, +7 more` (fork #2909).
/// A zero cap keeps the separator before the remainder, as the fork does.
pub fn format_call_site_lines(lines: &[u32], max: usize) -> String {
    let shown = lines.iter().take(max).map(u32::to_string).collect::<Vec<_>>().join(", ");
    if lines.len() > max {
        return format!("{shown}, +{} more", lines.len() - max);
    }
    shown
}
