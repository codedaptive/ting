//! Sums one tool's example scores.
use crate::scorecard::add_bands;
use crate::scorecard::add_tally;
use crate::scorecard::ExampleScore;
use crate::scorecard::SideTotals;

/// Each score's `answers` added into `by_kind[(score.kind, answer)]` field by field; `bands` and `reasons` added
/// element-wise; `misses` appended in order.
pub fn sum_scores(scores: &[ExampleScore]) -> SideTotals {
    let mut out = SideTotals::default();
    for score in scores {
        for (answer, tally) in &score.answers {
            add_tally(out.by_kind.entry((score.kind.clone(), answer.clone())).or_default(), *tally);
        }
        add_bands(&mut out.bands, &score.bands);
        out.reasons.0 += score.reasons.0;
        out.reasons.1 += score.reasons.1;
        out.misses.extend(score.misses.iter().cloned());
    }
    out
}
