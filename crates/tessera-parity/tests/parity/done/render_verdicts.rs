//! The text a Done 7, 13, 14 or 15 run prints: one line per verdict, each naming where the judged shape is printed,
//! then a tally.
use std::collections::BTreeSet;

use super::{RuleOutcome, RuleVerdict};

/// One line per verdict in the given order, `rule <rule> <answer>: PASS`, `FAIL: <why>` or `NOT RUN: <why>`, then
/// `(line <line>; <owner>)`, or `(<owner>)` when no line decides it. Then the tally `done-<item>: judged <a>
/// answers, <p> PASS, <f> FAIL, <n> NOT RUN`, where `a` counts distinct answer ids and `p`, `f` and `n` count
/// verdicts.
pub fn render_verdicts(item: u8, verdicts: &[RuleVerdict]) -> String {
    let mut text = String::new();
    let (mut passed, mut failed, mut not_run) = (0, 0, 0);
    for verdict in verdicts {
        let said = match &verdict.outcome {
            RuleOutcome::Pass => {
                passed += 1;
                "PASS".to_string()
            }
            RuleOutcome::Fail(why) => {
                failed += 1;
                format!("FAIL: {why}")
            }
            RuleOutcome::NotRun(why) => {
                not_run += 1;
                format!("NOT RUN: {why}")
            }
        };
        let (rule, answer, owner) = (verdict.rule, &verdict.answer, &verdict.owner);
        let entry = match verdict.line {
            Some(line) => format!("rule {rule} {answer}: {said} (line {line}; {owner})\n"),
            None => format!("rule {rule} {answer}: {said} ({owner})\n"),
        };
        text.push_str(&entry);
    }
    let answers: BTreeSet<&str> = verdicts
        .iter()
        .map(|verdict| verdict.answer.as_str())
        .collect();
    text.push_str(&format!(
        "done-{item}: judged {} answers, {passed} PASS, {failed} FAIL, {not_run} NOT RUN\n",
        answers.len()
    ));
    text
}
