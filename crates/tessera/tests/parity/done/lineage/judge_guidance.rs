use super::super::{RuleOutcome, RuleVerdict};

use super::{rule_81_form, CEILING_OWNER};

pub fn judge_guidance(run: &str, guidance: &[(String, String)], branches: &[&str]) -> Vec<RuleVerdict> {
    let verdict = |command: &str, outcome| RuleVerdict {
        rule: 81,
        answer: format!("{run}/guidance/{command}"),
        line: None,
        outcome,
        owner: CEILING_OWNER.into(),
    };
    let mut verdicts = Vec::new();
    for (command, raw) in guidance {
        let outcome = rule_81_form(command, raw, branches).map_or_else(RuleOutcome::Fail, |()| RuleOutcome::Pass);
        verdicts.push(verdict(command, outcome));
    }
    for command in ["query", "callers", "explore", "status", "prompt-hook", "call-status", "call-search"] {
        if !guidance.iter().any(|(key, _)| key == command) {
            verdicts.push(verdict(command, RuleOutcome::Fail("no answer".into())));
        }
    }
    verdicts
}
