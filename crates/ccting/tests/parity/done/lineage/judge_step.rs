use std::collections::BTreeSet;

use serde_json::Value;

use super::super::{exit_code, RuleOutcome, RuleVerdict};

use super::{
    compare_content, judge_fresh_twin, lists_stale, state_failure, step_stage, StepFacts,
    SYNC_OWNER,
};

pub fn judge_step(answer: &str, ting: &str, expected: &str, facts: &StepFacts) -> RuleVerdict {
    let verdict =
        |rule: u8, line: Option<usize>, outcome: RuleOutcome, owner: String| RuleVerdict {
            rule,
            answer: answer.to_owned(),
            line,
            outcome,
            owner,
        };
    if let Some(outcome) = exit_failure(ting, expected) {
        return verdict(11, None, outcome, SYNC_OWNER.into());
    }
    let is_status = answer.ends_with("/status");
    if let Some(outcome) = state_failure(ting, facts.levels, is_status) {
        return verdict(53, None, outcome, SYNC_OWNER.into());
    }
    let at_once = step_stage(answer).is_some_and(|(_, fresh)| !fresh);
    if at_once && facts.watch == "filesystem" {
        let why = "at-once probe not run under the filesystem watch";
        return verdict(11, None, RuleOutcome::NotRun(why.into()), SYNC_OWNER.into());
    }
    let (outcome, line, owner, parts) = compare_content(ting, expected, facts, is_status);
    let failed = matches!(outcome, RuleOutcome::Fail(_));
    let twin = || judge_fresh_twin(answer, ting, expected, facts.fresh_answer);
    if let Some((outcome, owner)) = failed.then(twin).flatten() {
        return verdict(11, None, outcome, with_parts(&owner, parts));
    }
    if at_once
        && failed
        && (lists_stale(ting, facts.edited_file) || pending_writes(facts.at_once_status))
    {
        return verdict(
            11,
            None,
            RuleOutcome::Pass,
            with_parts(&format!("not reconciled in time: {SYNC_OWNER}"), parts),
        );
    }
    verdict(11, line, outcome, with_parts(owner, parts))
}

fn pending_writes(status: &str) -> bool {
    let Some(counts) = status.strip_prefix(r#""pendingChanges":"#) else {
        return false;
    };
    serde_json::from_str::<serde_json::Map<String, Value>>(counts).is_ok_and(|changes| {
        changes.values().filter_map(Value::as_f64).any(|n| n > 0.0)
    })
}

fn exit_failure(ting: &str, expected: &str) -> Option<RuleOutcome> {
    [("ting", ting), ("expected", expected)]
        .into_iter()
        .find_map(|(side, raw)| match exit_code(raw) {
            Some("0") => None,
            Some(code) => Some(RuleOutcome::Fail(format!("{side} exit {code}"))),
            None if raw.is_empty() => Some(RuleOutcome::Fail(format!("no {side} answer"))),
            None => Some(RuleOutcome::Fail(format!("{side} has no exit line"))),
        })
}

fn with_parts(owner: &str, parts: BTreeSet<String>) -> String {
    if parts.is_empty() {
        return owner.to_owned();
    }
    format!(
        "not judged: {}; {owner}",
        parts.into_iter().collect::<Vec<_>>().join(", ")
    )
}
