//! Done 7's control: the profile must deny reading the index, or no command's PASS means anything.
use crate::done::{RuleOutcome, RuleVerdict};

/// The control's owner: the profile it proves; run_done_7 names a NOT RUN control's owner the same way.
pub(super) const CONTROL_OWNER: &str = "parity crates/tessera-parity/tests/parity/done/served/deny-ccting.sb";

/// Rule 39's verdict on the control, answer `control`, from the exit codes of `/bin/cat` reading the index's
/// database plain and under the profile: FAIL when the plain read failed (nothing to deny), FAIL when the sandboxed
/// read exited 0 (the profile denied nothing), else PASS.
pub fn judge_control(plain_code: i32, sandboxed_code: i32) -> RuleVerdict {
    let outcome = if plain_code != 0 {
        RuleOutcome::Fail(format!(
            "the unsandboxed read of the index failed (exit {plain_code}): nothing for the profile to deny"
        ))
    } else if sandboxed_code == 0 {
        RuleOutcome::Fail("the profile did not deny reading the index: the sandboxed read exited 0".to_string())
    } else {
        RuleOutcome::Pass
    };
    RuleVerdict { rule: 39, answer: "control".to_string(), line: None, outcome, owner: CONTROL_OWNER.to_string() }
}
