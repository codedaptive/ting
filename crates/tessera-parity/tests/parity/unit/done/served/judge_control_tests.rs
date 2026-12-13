use crate::done::served::judge_control;
use crate::done::{RuleOutcome, RuleVerdict};

fn zut_judge_control() {
    let fail = |why: &str| RuleOutcome::Fail(why.into());
    for (case, plain, sandboxed, want) in [
        ("denied under the profile", 0, 1, RuleOutcome::Pass),
        ("the plain read failed", 1, 1, fail("the unsandboxed read of the index failed (exit 1): nothing for the profile to deny")),
        ("the profile denied nothing", 0, 0, fail("the profile did not deny reading the index: the sandboxed read exited 0")),
    ] {
        let want = RuleVerdict {
            rule: 39,
            answer: "control".into(),
            line: None,
            outcome: want,
            owner: "parity crates/tessera-parity/tests/parity/done/served/deny-ccting.sb".into(),
        };
        assert_eq!(judge_control(plain, sandboxed), want, "{case}");
    }
}

case_table! {
    zut_judge_control,
}
