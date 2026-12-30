//! The judge of one query answer on Done 15's settled clone (SPEC-ting-server rules 52 and 53).
use super::{answer_state, same_revision, state_owner};
use crate::done::{RuleOutcome, RuleVerdict};

/// Where an index's write count is raised, in the write that finishes a job (rule 52). Rule 52 also reads the
/// revision: a full write (cold build or full sync) makes it at
/// crates/index/src/git_state/finish_git_index_state.rs:39, and the caller writes it
/// (crates/index/src/index/finish_index_build.rs:53 or crates/index/src/engine/finish_sync.rs:78).
const STATE_OWNER: &str = "store crates/store/src/database/index_state/record_finished_job.rs:24";

/// The verdicts on `raw`, answer `answer` (`<tool>/<id>`), read from a clone indexed once at `head` and left alone.
/// Rule 53: the answer names its state (text: `answer_state`'s foot; JSON: `indexState`), and lists no file stale,
/// since nothing on the clone changed. Rule 52, judged only when the state is named: the top layer's revision is
/// `head` (`same_revision`) and its write count is at least 1, the finished cold build.
pub fn judge_query_answer(answer: &str, raw: &str, head: &str) -> Vec<RuleVerdict> {
    let (state, json) = answer_state(raw);
    let verdict = |rule, line, failure: Option<String>, owner: &str| RuleVerdict {
        rule,
        answer: answer.to_string(),
        line,
        outcome: failure.map_or(RuleOutcome::Pass, RuleOutcome::Fail),
        owner: owner.to_string(),
    };
    let owner = state_owner(answer, json);
    let state = match state {
        Ok(state) => state,
        Err(why) => return vec![verdict(53, None, Some(format!("names no index state: {why}")), owner)],
    };
    let line = Some(state.line);
    let stale = (!state.stale.is_empty())
        .then(|| format!("lists {} stale on a clone nothing changed: {}", state.stale.len(), state.stale.join(", ")));
    let top = &state.layers[0];
    let revision = top.revision.as_deref().unwrap_or("no revision");
    let recorded = match (same_revision(revision, head), top.writes) {
        (false, _) => Some(format!("names revision {revision}, not the clone's HEAD {head}")),
        (true, 0) => Some("names write 0 after a finished cold build".to_string()),
        (true, _) => None,
    };
    vec![verdict(53, line, stale, owner), verdict(52, line, recorded, STATE_OWNER)]
}
