//! The correct-answer scorecard, as markdown.
use crate::scorecard::add_tally;
use crate::scorecard::CASE_KINDS;
use crate::scorecard::BANDS;
use crate::scorecard::EntryTally;
use crate::scorecard::SideTotals;

const ANSWERS: [&str; 4] = ["def", "callers", "callees", "reach"];

/// The scorecard at `commit`: Tessera and the fork side by side, never summed or
/// averaged together. The answer table, the band table, the reading of the score (server spec rule
/// 51), then the completeness reasons each side named (rule 45). A blank line follows each table, so
/// the lines after the band table read as prose, not table rows. The misses are not listed here:
/// render_scorecard_text lists each one once, by which side has it.
pub fn render_scorecard(commit: &str, tessera: &SideTotals, fork: &SideTotals) -> String {
    let ((ta, tb), (fa, fb)) = (tessera.reasons, fork.reasons);
    format!(
        "## Correct answers at {commit}\n\n{}\n{}\n\
         The confidence score is a ranking of how an edge was bound, not a probability (server spec rule 51).\n\
         Recall per band is not counted: a missed edge has no band.\n\
         Expected completeness reasons named: Tessera {ta}/{tb}, fork {fa}/{fb}.\n",
        answer_table(tessera, fork),
        band_table(tessera, fork),
    )
}

/// Recall, precision and the count of found entries whose line differs, per (kind, answer) either side has, in
/// CASE_KINDS then ANSWERS order, then one row per answer with kind `all` summing that side's kinds.
fn answer_table(tessera: &SideTotals, fork: &SideTotals) -> String {
    let mut out = String::from(
        "| Kind | Answer | Tessera recall | Tessera precision | Tessera line differs \
         | Fork recall | Fork precision | Fork line differs |\n",
    );
    out.push_str("|---|---|---|---|---|---|---|---|\n");
    for kind in CASE_KINDS {
        for answer in ANSWERS {
            let key = (kind.to_string(), answer.to_string());
            let side = |totals: &SideTotals| totals.by_kind.get(&key).copied();
            if side(tessera).is_some() || side(fork).is_some() {
                out.push_str(&tally_row(kind, answer, side(tessera).unwrap_or_default(), side(fork).unwrap_or_default()));
            }
        }
    }
    for answer in ANSWERS {
        let has = |totals: &SideTotals| totals.by_kind.keys().any(|(_, a)| a == answer);
        if has(tessera) || has(fork) {
            out.push_str(&tally_row("all", answer, all_kinds(tessera, answer), all_kinds(fork, answer)));
        }
    }
    out
}

/// Right and wrong per (band, name only) either side has, in BANDS order, name only `no` before `yes`.
fn band_table(tessera: &SideTotals, fork: &SideTotals) -> String {
    let mut out = String::from("| Band | Name only | Tessera right | Tessera wrong | Fork right | Fork wrong |\n");
    out.push_str("|---|---|---|---|---|---|\n");
    for key in BANDS.into_iter().flat_map(|band| [(band, false), (band, true)]) {
        if tessera.bands.contains_key(&key) || fork.bands.contains_key(&key) {
            let (tr, tw) = tessera.bands.get(&key).copied().unwrap_or_default();
            let (fr, fw) = fork.bands.get(&key).copied().unwrap_or_default();
            let named = if key.1 { "yes" } else { "no" };
            out.push_str(&format!("| {} | {named} | {tr} | {tw} | {fr} | {fw} |\n", key.0));
        }
    }
    out
}

/// One side's tallies for `answer`, summed over every kind.
fn all_kinds(totals: &SideTotals, answer: &str) -> EntryTally {
    let mut sum = EntryTally::default();
    for (_, tally) in totals.by_kind.iter().filter(|((_, a), _)| a == answer) {
        add_tally(&mut sum, *tally);
    }
    sum
}

fn tally_row(kind: &str, answer: &str, tessera: EntryTally, fork: EntryTally) -> String {
    let cells = [
        ratio(tessera.found, tessera.expected),
        ratio(tessera.right, tessera.returned),
        tessera.line_differs.to_string(),
        ratio(fork.found, fork.expected),
        ratio(fork.right, fork.returned),
        fork.line_differs.to_string(),
    ];
    format!("| {kind} | {answer} | {} |\n", cells.join(" | "))
}

/// `n/d (P%)`, P rounded half up to a whole percent; `-` when `d` is 0.
fn ratio(n: usize, d: usize) -> String {
    if d == 0 {
        return "-".into();
    }
    format!("{n}/{d} ({}%)", (200 * n + d) / (2 * d))
}
