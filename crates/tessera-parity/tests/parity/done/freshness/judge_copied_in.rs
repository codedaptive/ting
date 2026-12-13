//! The judge of Done 15's copied-in case (SPEC-ting-server rule 55, its copied-index bullet, with rule 52's count).
use super::{case_verdict, same_revision, step_state, CaseFiles};
use crate::done::{RuleOutcome, RuleVerdict};

/// The copy-in of a sibling's index (rules 11 and 12), whose recorded revision and count come with it.
const OWNER: &str = "sync crates/builder/src/seed/seed_from_sibling.rs:45";

/// Three rule 55 verdicts on the case (cases/copied-in.sh): the sibling's own answer (`main`) names `a` (facts) and its
/// write count is the sibling state's; the first call in the worktree (`first`) names `a` with that count (the copied
/// state, before its catch-up finished), or `b` with a higher count (a catch-up finished first: rule 52 raises the
/// count with each finished job), never `b` with the copied count; the fresh call (`fresh`) names `b`. A worktree that
/// had an index before its first call (`wt-indexed-before` yes) fails `first`: nothing was copied in. A case whose
/// facts.tsv lacks a, b or wt-indexed-before did not run: one NOT RUN verdict.
pub fn judge_copied_in(case: &CaseFiles) -> Vec<RuleVerdict> {
    let facts = ["a", "b", "wt-indexed-before"].map(|key| case.facts.get(key).map(String::as_str));
    let [Some(a), Some(b), Some(before)] = facts else {
        let why = "facts.tsv lacks a, b or wt-indexed-before: the case did not run".to_string();
        return vec![case_verdict(55, &case.case, "facts", (None, RuleOutcome::NotRun(why)), OWNER)];
    };
    let short = |commit: &str| commit.chars().take(7).collect::<String>();
    let top = |step: &str| {
        step_state(case, step).map_err(|why| (None, why)).map(|(_, state)| {
            let layer = &state.layers[0];
            (layer.revision.clone().unwrap_or_else(|| "no revision".into()), layer.writes, state.line)
        })
    };
    let main = top("main").and_then(|(revision, writes, line)| {
        if same_revision(&revision, a) {
            Ok((writes, line))
        } else {
            Err((Some(line), format!("the sibling names {revision}, not its commit {}", short(a))))
        }
    });
    let copied = main.as_ref().map(|(writes, _)| *writes);
    let first = top("first").and_then(|(revision, writes, line)| {
        let sibling = copied.as_ref().map_err(|_| (None, "the sibling's state is unknown: its answer failed".to_string()))?;
        if before == "yes" {
            return Err((None, "the worktree had an index before its first call, so none was copied in".into()));
        }
        match (same_revision(&revision, a), same_revision(&revision, b)) {
            (true, _) if writes == *sibling => Ok(Some(line)),
            (_, true) if writes > *sibling => Ok(Some(line)),
            (_, true) => Err((Some(line), format!("names its own {} at the copied write {writes}, before its catch-up finished", short(b)))),
            _ => Err((Some(line), format!("names {revision} write {writes}; the copied state is {} write {sibling}", short(a)))),
        }
    });
    let fresh = top("fresh").and_then(|(revision, _, line)| {
        if same_revision(&revision, b) {
            Ok(Some(line))
        } else {
            Err((Some(line), format!("the fresh call names {revision}, not the worktree's {}", short(b))))
        }
    });
    let judged = |outcome: Result<Option<usize>, (Option<usize>, String)>| match outcome {
        Ok(line) => (line, RuleOutcome::Pass),
        Err((line, why)) => (line, RuleOutcome::Fail(why)),
    };
    vec![
        case_verdict(55, &case.case, "main", judged(main.map(|(_, line)| Some(line))), OWNER),
        case_verdict(55, &case.case, "first", judged(first), OWNER),
        case_verdict(55, &case.case, "fresh", judged(fresh), OWNER),
    ]
}
