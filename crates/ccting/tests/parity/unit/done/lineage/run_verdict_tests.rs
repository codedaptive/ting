// codechi:test zut
use crate::done::lineage::run_verdict;
use crate::done::RuleOutcome::{Fail, NotRun, Pass};
use crate::done::RuleVerdict;

#[test]
fn zut_run_verdict() {
    for (outcomes, want) in [
        (vec![Pass], "PASS"),
        (vec![Pass, Fail("x".into())], "FAIL"),
        (vec![Pass, NotRun("NOT READY: level_3 after 900 seconds".into())], "NOT READY"),
        (vec![NotRun("x".into())], "NOT RUN"),
        (vec![], "NOT RUN"),
    ] {
        let verdicts: Vec<_> = outcomes
            .into_iter()
            .map(|outcome| RuleVerdict {
                rule: 81,
                answer: "ting-plain-4/depth/level-1".into(),
                line: None,
                outcome,
                owner: "o".into(),
            })
            .collect();
        assert_eq!(run_verdict(&verdicts), want, "{verdicts:?}");
    }
}
