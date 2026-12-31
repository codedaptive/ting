use crate::done::freshness::{json_state, same_revision, split_raw, text_state};
use crate::done::Assertion;

pub fn judge_own_commit(answers: &[(String, String, String)], head: &str) -> Assertion {
    let judged: Vec<(&str, Option<String>)> = answers
        .iter()
        .filter(|(_, worktree, _)| worktree.trim_end().ends_with("--- exit 0 ---"))
        .map(|(name, worktree, _)| (name.as_str(), own_revision(worktree)))
        .collect();
    let failing: Vec<String> = judged
        .iter()
        .filter_map(|(name, revision)| match revision {
            Some(revision) if same_revision(revision, head) => None,
            Some(revision) => Some(format!("{name} (revision {revision})")),
            None => Some(format!("{name} (no state)")),
        })
        .collect();
    Assertion {
        id: "6b3".into(),
        pass: !judged.is_empty() && failing.is_empty(),
        evidence: format!(
            "{} worktree answers judged against HEAD {head}; failing: [{}]",
            judged.len(),
            failing.join("; ")
        ),
        owner: "tools".into(),
        site: "crates/tool-support/src/completeness/index_state_json.rs:18".into(),
    }
}

fn own_revision(answer: &str) -> Option<String> {
    let raw = split_raw(answer);
    let state = json_state(&raw.stdout.join("\n")).or_else(|_| text_state(&raw)).ok()?;
    state.layers.into_iter().next()?.revision
}
