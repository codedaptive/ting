//! The judge of Done 15's cut-short case (SPEC-ting-server rule 56).
use super::{case_verdict, same_revision, step_state, CaseFiles};
use crate::done::{RuleOutcome, RuleVerdict};

/// Where an answer's state adds `incomplete-index`: a layer whose last job did not finish, or has no record of one.
const OWNER: &str = "tools crates/tool-support/src/completeness/completeness_add_state.rs:14";
/// The words the adapter's answer gives when the `tool index` process it ran was killed (exit 2).
const KILLED: &str = "child ended by SIGKILL";

/// One rule 56 verdict per callers answer (`callers-text`, `callers-json`) asked after the case's cold build was killed
/// partway (cases/cut-short.sh). The case happened only when facts.tsv says `killed yes`, the build's answer
/// (`index`) exits 2 naming `child ended by SIGKILL`, and facts.tsv names the clone's `head`; otherwise one NOT RUN
/// verdict says which did not. Each answer must name a state (else FAIL). One that gives `incomplete-index` PASSes when
/// its top layer is write 0 at no revision or `head`, the killed build's own index. One that does not PASSes when its
/// top layer is write 1 or more at `head`: a job finished after the kill, which is the last finished state; FAIL at
/// write 0 (a half-built index answered as finished) or at another revision.
pub fn judge_cut_short(case: &CaseFiles) -> Vec<RuleVerdict> {
    let head = match happened(case) {
        Ok(head) => head,
        Err((step, why)) => return vec![case_verdict(56, &case.case, step, (None, RuleOutcome::NotRun(why)), OWNER)],
    };
    let short: String = head.chars().take(7).collect();
    ["callers-text", "callers-json"]
        .iter()
        .map(|step| {
            let state = match step_state(case, step) {
                Ok((_, state)) => state,
                Err(why) => return case_verdict(56, &case.case, step, (None, RuleOutcome::Fail(why)), OWNER),
            };
            let top = &state.layers[0];
            let at_head = top.revision.as_deref().is_some_and(|revision| same_revision(revision, head));
            let named = top.revision.as_deref().unwrap_or("no revision");
            let failure = match (state.incomplete, top.writes) {
                (true, 0) if top.revision.is_none() || at_head => None,
                (true, writes) => Some(format!(
                    "gives `incomplete-index` at {named} write {writes}: the killed build's index is write 0 at no revision or {short}"
                )),
                (false, 0) => {
                    Some("a half-built index answered as finished: write 0 with no `incomplete-index`".to_string())
                }
                (false, _) if at_head => None,
                (false, writes) => Some(format!("names {named} write {writes}: not the last finished state, {short}")),
            };
            let outcome = failure.map_or(RuleOutcome::Pass, RuleOutcome::Fail);
            case_verdict(56, &case.case, step, (Some(state.line), outcome), OWNER)
        })
        .collect()
}

/// The clone's `head` when the case happened as scripted, else the step to report and why it was not.
fn happened(case: &CaseFiles) -> Result<&str, (&'static str, String)> {
    if case.facts.get("killed").map(String::as_str) != Some("yes") {
        let why = case.facts.get("why").map_or("the case did not run", String::as_str);
        return Err(("index", format!("the build could not be cut short: {why}")));
    }
    let raw = case.steps.get("index").ok_or(("index", "the case wrote no `index` answer".to_string()))?;
    let exit = raw.lines().rev().find_map(|line| line.strip_prefix("--- exit ")?.strip_suffix(" ---"));
    match exit {
        Some("0") => return Err(("index", "the build finished before the kill: it exited 0".to_string())),
        Some("2") if raw.contains(KILLED) => {}
        Some(code) => {
            let why = format!("the build exited {code}, not 2 with `{KILLED}`: the kill did not cut it short");
            return Err(("index", why));
        }
        None => return Err(("index", "the `index` answer has no `--- exit N ---` line".to_string())),
    }
    case.facts
        .get("head")
        .map(String::as_str)
        .ok_or(("facts", "facts.tsv lacks head: the case did not run".to_string()))
}
