//! Done 4's rule: Tessera's cold index takes no more wall time than the fork's (MISSION, Done 4), and both index
//! the same files.
use super::{seconds_text, side_name, RunRecord, Side};
use crate::done::RuleOutcome;

/// PASS when every run exited 0, all four file counts were read and agree, and Tessera's total wall over its two
/// runs is at most the fork's over its two (equal passes). Otherwise FAIL with every reason, joined by "; ": each
/// non-zero exit, then the file counts, then the wall. `runs` are in read_run_records' order (fork is runs 1 and 4).
pub fn judge_cold_index(runs: &[RunRecord]) -> RuleOutcome {
    let mut reasons: Vec<String> = runs
        .iter()
        .filter(|run| run.exit != 0)
        .map(|run| format!("run {} {} exited {}", run.order, side_name(run.side), run.exit))
        .collect();
    reasons.extend(files_reasons(runs));
    let (tessera, fork) = (wall_total(runs, Side::Tessera), wall_total(runs, Side::Fork));
    if tessera > fork {
        reasons.push(format!(
            "tessera's total wall {} s is more than the fork's {} s",
            seconds_text(tessera),
            seconds_text(fork)
        ));
    }
    if reasons.is_empty() {
        RuleOutcome::Pass
    } else {
        RuleOutcome::Fail(reasons.join("; "))
    }
}

/// One reason per run whose files count was not read; else one when the four counts differ; else none.
fn files_reasons(runs: &[RunRecord]) -> Vec<String> {
    let unread: Vec<String> = runs
        .iter()
        .filter(|run| run.files.is_none())
        .map(|run| format!("run {} {}: files count not read", run.order, side_name(run.side)))
        .collect();
    if !unread.is_empty() {
        return unread;
    }
    let counts: Vec<u64> = runs.iter().filter_map(|run| run.files).collect();
    if counts.windows(2).all(|pair| pair[0] == pair[1]) {
        return Vec::new();
    }
    let of = |side: Side| -> String {
        let side_counts: Vec<String> =
            runs.iter().filter(|run| run.side == side).filter_map(|run| run.files).map(|n| n.to_string()).collect();
        side_counts.join("/")
    };
    vec![format!("files count differs: fork {}, tessera {}", of(Side::Fork), of(Side::Tessera))]
}

fn wall_total(runs: &[RunRecord], side: Side) -> u64 {
    runs.iter().filter(|run| run.side == side).map(|run| run.wall_ms).sum()
}
