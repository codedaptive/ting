use serde_json::Value;

use super::super::freshness::split_raw;
use super::super::{stdout_json, RuleOutcome};

use super::{step_stage, SYNC_OWNER};

const HEAD_UNCHECKED: &str = "the check of HEAD did not answer within the call's time bound";

pub fn judge_fresh_twin(
    answer: &str,
    ting: &str,
    expected: &str,
    fresh_answer: &str,
) -> Option<(RuleOutcome, String)> {
    let after_restart = step_stage(answer)
        .is_some_and(|(step, fresh)| !fresh && step == "missed-watch/after-restart");
    let head_unchecked = answer_json(ting)["completeness"]["reasons"]
        .as_array()
        .is_some_and(|reasons| {
            reasons.iter().any(|reason| {
                reason["kind"] == "stale"
                    && reason["detail"].as_str().is_some_and(|d| d.contains(HEAD_UNCHECKED))
            })
        });
    if !(after_restart && head_unchecked && answer.ends_with("/query")) {
        return None;
    }
    let names = |raw: &str| -> Vec<String> {
        answer_json(raw)["results"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|hit| hit["node"]["name"].as_str().map(str::to_owned))
            .collect()
    };
    let found = names(fresh_answer);
    let mut missing = names(expected);
    if missing.is_empty() {
        return None;
    }
    missing.retain(|name| !found.contains(name));
    Some(if missing.is_empty() {
        (RuleOutcome::Pass, format!("head not checked in time: {SYNC_OWNER}"))
    } else {
        let why = format!("stale first answer; the -fresh answer lacks {}", missing.join(", "));
        (RuleOutcome::Fail(why), SYNC_OWNER.to_owned())
    })
}

fn answer_json(raw: &str) -> Value {
    stdout_json(&split_raw(raw).stdout).unwrap_or_default()
}
