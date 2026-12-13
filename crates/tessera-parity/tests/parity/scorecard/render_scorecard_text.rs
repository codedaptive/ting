//! The whole SCORECARD text: the run line, the scorecard, and both sides' misses set against each
//! other.
use std::collections::BTreeSet;

use crate::scorecard::render_scorecard;
use crate::scorecard::SideTotals;

const REASON_NOT_NAMED: &str = "reason not named";

/// The SCORECARD text for `run` (the line naming both tools' versions and the labels): a
/// `# Scorecards` heading, the run line, render_scorecard at `commit`, then Tessera's misses set
/// against the fork's in four groups (Tessera wrong where the fork is right; both wrong, reason not
/// named; both wrong, edges; the fork wrong where Tessera is right), each sorted by byte order with
/// duplicates once, `None.` when empty. Each miss is sorted by which side has it so the misses
/// Tessera alone has, the gaps to close against the fork, stand apart from the ones both tools
/// share and from those only the fork has.
pub fn render_scorecard_text(
    run: &str,
    commit: &str,
    tessera: &SideTotals,
    fork: &SideTotals,
) -> String {
    let ours: BTreeSet<&str> = tessera.misses.iter().map(String::as_str).collect();
    let theirs: BTreeSet<&str> = fork.misses.iter().map(String::as_str).collect();
    let (reasons, edges): (Vec<&str>, Vec<&str>) =
        ours.intersection(&theirs).partition(|miss| miss.contains(REASON_NOT_NAMED));
    let groups = [
        ("Tessera wrong where the fork is right", ours.difference(&theirs).copied().collect()),
        ("Both wrong: reason not named", reasons),
        ("Both wrong: edges", edges),
        (
            "Fork wrong where Tessera is right",
            theirs.difference(&ours).copied().collect::<Vec<_>>(),
        ),
    ];
    let mut out = format!(
        "# Scorecards\n\n{run}\n\n{}\n### Tessera misses against the fork's\n\n",
        render_scorecard(commit, tessera, fork)
    );
    for (title, misses) in groups {
        out.push_str(&format!("#### {title} ({})\n", misses.len()));
        if misses.is_empty() {
            out.push_str("None.\n");
        }
        for miss in misses {
            out.push_str(&format!("- {miss}\n"));
        }
        out.push('\n');
    }
    out
}
