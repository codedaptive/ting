//! Rule 48 on one answer: affected says it measures graph reachability, not test coverage.
use super::{stdout_json, DoneAnswer};
use crate::done::{RuleOutcome, RuleVerdict};

/// The line affected's text opens with (SPEC-ting-server rule 48).
const BASIS_LINE: &str = "Tests reached through the code graph, not tests shown to cover the change.";
/// The `basis` affected's JSON carries (rule 48).
const BASIS: &str = "graph-reachability";

/// Rule 48's verdict on an affected answer; None for any other tool and for the `--quiet` form, which prints its
/// entries alone. Text: the first stdout line is exactly the basis line. JSON: `"basis": "graph-reachability"`.
pub fn judge_affected_basis(answer: &DoneAnswer) -> Option<RuleVerdict> {
    if answer.tool != "affected" || answer.quiet {
        return None;
    }
    let (failure, line, owner) = match stdout_json(answer) {
        Some(value) => {
            let failure = (value["basis"] != BASIS).then(|| format!("basis is {}, not \"{BASIS}\"", value["basis"]));
            (failure, None, "print_affected.rs:78")
        }
        None => {
            let first = answer.stdout.first().map(String::as_str).unwrap_or_default();
            let failure = (first != BASIS_LINE).then(|| format!("opens with `{first}`, not the basis line"));
            (failure, Some(1), "print_affected.rs:91")
        }
    };
    Some(RuleVerdict {
        rule: 48,
        answer: answer.id.clone(),
        line,
        outcome: failure.map_or(RuleOutcome::Pass, RuleOutcome::Fail),
        owner: format!("server crates/cli-nav/src/explore_commands/affected/{owner}"),
    })
}
