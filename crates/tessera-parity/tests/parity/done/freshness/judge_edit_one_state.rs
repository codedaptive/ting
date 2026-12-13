//! Rule 54's judge of Done 15's edit-while-query case (SPEC-ting-server rule 54: one answer reads one state).
use super::{case_verdict, edit_lines, step_state, CaseFiles, NamedState};
use crate::done::{RuleOutcome, RuleVerdict};

/// The store's one-state read: a write that commits while an answer reads is not in it, and the next call sees it.
const OWNER: &str = "store crates/store/src/database/index_state/read_one_state.rs:15";
/// The case's steps, in the order they ran: two queries started before the edit landed, then the same two after.
const STEPS: [&str; 4] = ["during-explore", "during-node", "after-explore", "after-node"];

/// One rule 54 verdict per step of the case (cases/edit-while-query.sh). Every step FAILs when its answer names no
/// state. A during step names one state, which PASSes (an unsettled read says so, and passes too); it is NOT RUN when
/// facts.tsv does not say `edited-first yes` (no write landed while it read). An after step compares its top layer's
/// write count with its during step's: PASS when it is higher, or equal while the during answer already shows the edit
/// (`edit_lines`: the marker or the edge), or when either read was unsettled; FAIL otherwise, as the edit's catch-up
/// was not seen by the next answer; NOT RUN when the during answer names no state. A case whose facts.tsv lacks fn,
/// callee or marker did not run: one NOT RUN verdict.
pub fn judge_edit_one_state(case: &CaseFiles) -> Vec<RuleVerdict> {
    let facts = ["fn", "callee", "marker"].map(|key| case.facts.get(key).map(String::as_str));
    let [Some(fn_name), Some(callee), Some(marker)] = facts else {
        let why = "facts.tsv lacks fn, callee or marker: the case did not run".to_string();
        return vec![case_verdict(54, &case.case, "facts", (None, RuleOutcome::NotRun(why)), OWNER)];
    };
    let edited_first = case.facts.get("edited-first").map(String::as_str) == Some("yes");
    let during = |state: &NamedState| {
        if edited_first {
            (Some(state.line), RuleOutcome::Pass)
        } else {
            let why = "the edit landed after the during answers were written: no write landed while they read";
            (Some(state.line), RuleOutcome::NotRun(why.to_string()))
        }
    };
    let after = |tool: &str, state: &NamedState| {
        let Ok((text, earlier)) = step_state(case, &format!("during-{tool}")) else {
            let why = format!("the during-{tool} answer names no state: nothing to compare with");
            return (Some(state.line), RuleOutcome::NotRun(why));
        };
        let (now, then) = (state.layers[0].writes, earlier.layers[0].writes);
        let caught_up = now > then || (now == then && edit_lines(text, fn_name, callee, marker) != (None, None));
        if state.unsettled || earlier.unsettled || caught_up {
            return (Some(state.line), RuleOutcome::Pass);
        }
        let why = format!(
            "write {now}, not above the during answer's write {then}: the edit's catch-up was not seen by the next answer"
        );
        (Some(state.line), RuleOutcome::Fail(why))
    };
    STEPS
        .iter()
        .map(|step| {
            let judged = match (step_state(case, step), step.split_once('-')) {
                (Err(why), _) => (None, RuleOutcome::Fail(why)),
                (Ok((_, state)), Some(("after", tool))) => after(tool, &state),
                (Ok((_, state)), _) => during(&state),
            };
            case_verdict(54, &case.case, step, judged, OWNER)
        })
        .collect()
}
