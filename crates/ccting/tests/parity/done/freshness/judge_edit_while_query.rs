//! The judge of Done 15's edit-while-query case (SPEC-ting-server rule 55).
use super::{case_verdict, edit_lines, step_state, CaseFiles};
use crate::done::{RuleOutcome, RuleVerdict};

/// The case's steps, in the order they ran: two queries started before the edit landed, then the same two after.
const STEPS: [&str; 4] = ["during-explore", "during-node", "after-explore", "after-node"];

/// One rule 55 verdict per step of the case (cases/edit-while-query.sh): the answer names a state, and either
/// says its read was unsettled, or shows the new function `fn` (facts) consistently (`edit_lines`): its source with
/// the `marker` and its edge to `callee`, or neither (an older state, or the file's source left out). FAIL: the marker
/// without the edge or the edge without the marker (lines from disk beside relationships from an older state), or the
/// marker shown while the file is listed `Stale:`. When facts.tsv does not say `edited-first yes`, the edit landed
/// after a during answer was written, so the two during steps are NOT RUN: there was no race to judge. A case whose
/// facts.tsv lacks file, fn, callee or marker did not run: one NOT RUN verdict.
pub fn judge_edit_while_query(case: &CaseFiles) -> Vec<RuleVerdict> {
    let facts = ["file", "fn", "callee", "marker"].map(|key| case.facts.get(key).map(String::as_str));
    let [Some(file), Some(fn_name), Some(callee), Some(marker)] = facts else {
        let why = "facts.tsv lacks file, fn, callee or marker: the case did not run".to_string();
        return vec![case_verdict(55, &case.case, "facts", (None, RuleOutcome::NotRun(why)), OWNER_EXPLORE)];
    };
    let edited_first = case.facts.get("edited-first").map(String::as_str) == Some("yes");
    let edge_words = format!("{fn_name} → {callee}");
    let judge = |step: &str| {
        let (text, state) = match step_state(case, step) {
            Ok(found) => found,
            Err(why) => return (None, RuleOutcome::Fail(why)),
        };
        if state.unsettled {
            return (Some(state.line), RuleOutcome::Pass);
        }
        let stale = state.stale.iter().any(|path| path == file);
        match edit_lines(text, fn_name, callee, marker) {
            (Some(at), _) if stale => {
                (Some(at), RuleOutcome::Fail(format!("shows `{marker}` from disk while it lists {file} stale")))
            }
            (Some(_), Some(_)) | (None, None) => (Some(state.line), RuleOutcome::Pass),
            (Some(at), None) => (Some(at), RuleOutcome::Fail(format!("shows `{marker}` but no edge {edge_words}: lines from disk beside relationships from an older state"))),
            (None, Some(at)) => (Some(at), RuleOutcome::Fail(format!("shows the edge {edge_words} but not `{marker}`: relationships from a newer state than the source"))),
        }
    };
    STEPS
        .iter()
        .map(|step| {
            let owner = if step.ends_with("node") { OWNER_NODE } else { OWNER_EXPLORE };
            let judged = if step.starts_with("during") && !edited_first {
                let why = "the edit landed after the during answers were written: no race to judge".to_string();
                (None, RuleOutcome::NotRun(why))
            } else {
                judge(step)
            };
            case_verdict(55, &case.case, step, judged, owner)
        })
        .collect()
}

/// Explore's read: caught up once, and read again, only when the read used a file that differs on disk or the folder's revision moved.
const OWNER_EXPLORE: &str = "tools crates/tool-explore/src/handlers/explore/explore_parts.rs:82";
/// Node's section: a file that differs on disk gets the stale section, its source left out.
const OWNER_NODE: &str = "tools crates/tool-node/src/handlers/node/render_node_section.rs:20";
