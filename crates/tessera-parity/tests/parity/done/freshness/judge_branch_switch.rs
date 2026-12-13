//! The judge of Done 15's branch-switch case (SPEC-ting-server rule 55, its branch-switch bullet).
use super::{case_verdict, is_source_line, same_revision, split_raw, step_state, CaseFiles};
use crate::done::{RuleOutcome, RuleVerdict};

/// Explore's read: caught up once, and read again, only when the read used a file that differs on disk or the folder's revision moved.
const OWNER_EXPLORE: &str = "tools crates/tool-explore/src/handlers/explore/explore_parts.rs:82";
/// Node's section: a file that differs on disk gets the stale section, its source left out.
const OWNER_NODE: &str = "tools crates/tool-node/src/handlers/node/render_node_section.rs:20";

/// Three rule 55 verdicts on the case (cases/branch-switch.sh), after a checkout from `pin` to `old` (facts). Each of
/// the two answers asked at once (`at-once-explore` on the differing `file`, `at-once-node` on `symbol`, the function
/// only the pin's copy defines) passes when its read was unsettled, when it caught up (its top revision is `old` and no
/// source line shows `symbol`), or when it names both revisions and lists `file` as `Stale:`. The fresh answer
/// (`fresh-explore`) passes when its top revision is `old`. A case whose facts.tsv lacks pin, old, file or symbol did
/// not run: one NOT RUN verdict.
pub fn judge_branch_switch(case: &CaseFiles) -> Vec<RuleVerdict> {
    let facts = ["pin", "old", "file", "symbol"].map(|key| case.facts.get(key).map(String::as_str));
    let [Some(pin), Some(old), Some(file), Some(symbol)] = facts else {
        let why = "facts.tsv lacks pin, old, file or symbol: the case did not run".to_string();
        return vec![case_verdict(55, &case.case, "facts", (None, RuleOutcome::NotRun(why)), OWNER_EXPLORE)];
    };
    let short = |commit: &str| commit.chars().take(7).collect::<String>();
    let at_once = |step: &str| {
        let owner = if step.ends_with("node") { OWNER_NODE } else { OWNER_EXPLORE };
        let (text, state) = match step_state(case, step) {
            Ok(found) => found,
            Err(why) => return case_verdict(55, &case.case, step, (None, RuleOutcome::Fail(why)), owner),
        };
        let top = state.layers[0].revision.as_deref().unwrap_or("no revision");
        let lines = split_raw(text).stdout;
        let pass = (Some(state.line), RuleOutcome::Pass);
        let judged = if state.unsettled {
            pass
        } else if same_revision(top, old) {
            match lines.iter().position(|line| is_source_line(line) && line.contains(symbol)) {
                None => pass,
                Some(at) => (Some(at + 1), RuleOutcome::Fail(format!("names {} but shows `{symbol}`, which only {} has", short(old), short(pin)))),
            }
        } else if same_revision(top, pin)
            && [pin, old].iter().all(|commit| text.contains(&short(commit)))
            && state.stale.iter().any(|path| path == file)
        {
            pass
        } else {
            (Some(state.line), RuleOutcome::Fail(format!("names {top} after the checkout to {}, without both revisions and {file} listed stale", short(old))))
        };
        case_verdict(55, &case.case, step, judged, owner)
    };
    let fresh = match step_state(case, "fresh-explore") {
        Err(why) => (None, RuleOutcome::Fail(why)),
        Ok((_, state)) => match state.layers[0].revision.as_deref().unwrap_or("no revision") {
            top if same_revision(top, old) => (Some(state.line), RuleOutcome::Pass),
            top => (Some(state.line), RuleOutcome::Fail(format!("the fresh answer names {top}, not the checked-out {}", short(old)))),
        },
    };
    vec![at_once("at-once-explore"), at_once("at-once-node"), case_verdict(55, &case.case, "fresh-explore", fresh, OWNER_EXPLORE)]
}
