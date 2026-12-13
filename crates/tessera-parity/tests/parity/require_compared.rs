//! The guard that fails a harness step which compared nothing.

/// Ok when `count` items were compared; when none were, an error saying nothing was compared, with `what` naming
/// what was missing. Both harness steps call it: `harness_compare` with the two answer sets' sizes and
/// `harness_scenarios` with the number of golden scenarios, so an empty input fails the step instead of passing.
pub fn require_compared(count: usize, what: &str) -> Result<(), String> {
    if count == 0 {
        return Err(format!("nothing was compared: {what}"));
    }
    Ok(())
}
