//! One burn-down row: matched over total and the judged and reported counts for the Done-1 tools, then judged/
//! compared for the seven C2 tools in a stable order, so successive runs are comparable, and the unresolved count over
//! every tally.
use crate::tool_tally::ToolTally;

/// Scenario answers count toward Done 2, not Done 1, so they stay out of matched/total and the judged and reported
/// counts.
const DONE_2_TOOL: &str = "scenarios";

/// `| date | commit | matched M/T | judged J | reported R |`, then ` <tool> d/c |` for each C2 tool and
/// ` unresolved k |`.
/// A compared answer matches when it is equal, known, better or reported (not judged); T counts skipped ones too.
pub fn burndown_row(tallies: &[ToolTally], date: &str, commit: &str) -> String {
    let done_1 = tallies.iter().filter(|t| t.tool != DONE_2_TOOL);
    let (matched, total, judged, reported) = done_1.fold((0, 0, 0, 0), |(m, n, j, r), t| {
        (m + t.equal + t.known + t.better + t.reported, n + t.compared + t.skipped, j + t.different, r + t.reported)
    });
    let mut row = format!("| {date} | {commit} | matched {matched}/{total} | judged {judged} | reported {reported} |");
    for tool in ["status", "files", "search", "callers", "callees", "impact", "node"] {
        let (different, compared) = tallies.iter().find(|t| t.tool == tool)
            .map(|t| (t.different, t.compared)).unwrap_or((0, 0));
        row.push_str(&format!(" {tool} {different}/{compared} |"));
    }
    row.push_str(&format!(" unresolved {} |\n", tallies.iter().map(|t| t.k28).sum::<usize>()));
    row
}
