use crate::done::{RuleOutcome, RuleVerdict};

use super::{exit_code, expected_difference, rule_81_form};

pub fn judge_guidance(
    run: &str,
    guidance: &[(String, String)],
    version: &str,
    table: &str,
    branches: &[&str],
) -> Vec<RuleVerdict> {
    let difference = expected_difference(table, "nine-levels", version);
    let verdict = |command: &str, outcome| RuleVerdict {
        rule: 81,
        answer: format!("{run}/guidance/{command}"),
        line: None,
        outcome,
        owner: "server crates/server-host/src/overlay/layer_bases.rs:4".into(),
    };
    let mut verdicts = Vec::new();
    for (command, raw) in guidance {
        let outcome = match (rule_81_form(command, raw, branches), &difference) {
            (Ok(()), _) => RuleOutcome::Pass,
            (Err(why), Some(reason)) if exit_code(raw) == Some("0") => {
                RuleOutcome::NotRun(format!("expected difference on ting {version}: {reason}; seen: {why}"))
            }
            (Err(why), _) => RuleOutcome::Fail(why),
        };
        verdicts.push(verdict(command, outcome));
    }
    for command in ["query", "callers", "explore", "status", "prompt-hook", "call-status", "call-search"] {
        if !guidance.iter().any(|(key, _)| key == command) {
            verdicts.push(verdict(command, RuleOutcome::Fail("no answer".into())));
        }
    }
    verdicts
}
