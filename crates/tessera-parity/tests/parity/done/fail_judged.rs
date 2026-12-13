//! The one rule every Done step ends on: a judged FAIL fails the step.

/// Panics, naming `check` and the count, when `failed` items were judged FAIL; returns otherwise.
///
/// Each Done step writes its verdict or report and prints its judged line first, then calls this, so the ccjin
/// receipt reads failed exactly when an item FAILed. NOT RUN is not a failure here: the script tells a NOT RUN apart
/// from the judged line, and only the FAIL count is passed in.
pub fn fail_judged(check: &str, failed: usize) {
    if failed > 0 {
        panic!("{check}: {failed} judged FAIL");
    }
}
