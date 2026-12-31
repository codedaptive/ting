//! Done 6 (b): the worktree answers, and they equal a fresh full index's answers of the same files.
use std::collections::BTreeSet;

use crate::done::Assertion;

use super::{normalise_answer, strip_index_state};

/// A code site an assertion names: its file:line and the lane that owns it.
type Site = (&'static str, &'static str);

/// The queries bin/done-6.sh asks, in name order: each must have an answer, and no other may.
const QUERIES: [&str; 9] = [
    "callees-g1",
    "callers-f2",
    "callers-g7",
    "impact-f1",
    "query-added",
    "query-dirty5",
    "query-f10",
    "query-f3",
    "query-h1",
];
/// The server's project opener: a root's index is opened here.
const OPENER: Site = ("crates/tool-support/src/project/open_indexed_project.rs:13", "tools");
/// A plain index's open: a fresh index that fails here gives no reference answer.
const PLAIN_OPEN: Site = ("crates/tool-support/src/project/indexed_project_open.rs:18", "tools");
/// The options the overlay sync runs with (the project's scan config, git off, as a job step, and the caller's
/// resolve), which decide what the overlay holds: answers that differ from the fresh index's start here.
const MERGED_VIEW: Site = ("crates/index/src/overlay/sync_overlay.rs:87", "sync");

pub fn judge_answers(answers: &[(String, String, String)], worktree_root: &str, fresh_root: &str) -> Vec<Assertion> {
    let names: BTreeSet<&str> = answers.iter().map(|(name, _, _)| name.as_str()).collect();
    let missing: Vec<&str> = QUERIES.into_iter().filter(|query| !names.contains(query)).collect();
    let unexpected: Vec<&str> = names.iter().copied().filter(|name| !QUERIES.contains(name)).collect();
    let complete = missing.is_empty() && unexpected.is_empty();
    let listed = format!("missing: [{}]; unexpected: [{}]", missing.join(", "), unexpected.join(", "));
    let failed: Vec<String> = answers
        .iter()
        .filter(|(_, worktree, _)| !exits_0(worktree))
        .map(|(name, worktree, _)| {
            let exit = worktree.trim_end().lines().last().unwrap_or("");
            let stderr = worktree.lines().skip_while(|line| *line != "--- stderr ---").nth(1).unwrap_or("");
            format!("{name} ({exit} {})", normalise_answer(stderr, worktree_root).trim_end())
        })
        .collect();
    let differing: Vec<(String, Site)> =
        answers.iter().filter_map(|row| answer_failure(row, worktree_root, fresh_root)).collect();
    let total = answers.len();
    vec![
        assertion(
            "6b1",
            complete && failed.is_empty(),
            format!("{} of {total} worktree answers exit 0; failed: [{}]; {listed}", total - failed.len(), failed.join("; ")),
            OPENER,
        ),
        assertion(
            "6b2",
            complete && differing.is_empty(),
            format!(
                "{} of {total} worktree answers equal the fresh index's; differing: [{}]; {listed}",
                total - differing.len(),
                differing.iter().map(|(failure, _)| failure.as_str()).collect::<Vec<_>>().join("; ")
            ),
            differing.first().map_or(OPENER, |(_, site)| *site),
        ),
    ]
}

fn answer_failure(
    (name, worktree, fresh): &(String, String, String),
    worktree_root: &str,
    fresh_root: &str,
) -> Option<(String, Site)> {
    let (reason, site) = if !exits_0(worktree) {
        ("worktree exit is not 0", OPENER)
    } else if !exits_0(fresh) {
        ("fresh exit is not 0", PLAIN_OPEN)
    } else if normalise_answer(&strip_index_state(worktree, fresh, false, false), worktree_root)
        != normalise_answer(&strip_index_state(fresh, worktree, false, false), fresh_root)
    {
        ("answers differ", MERGED_VIEW)
    } else {
        return None;
    };
    Some((format!("{name} ({reason}: {})", site.0), site))
}

fn exits_0(answer: &str) -> bool {
    answer.trim_end().ends_with("--- exit 0 ---")
}

fn assertion(id: &str, pass: bool, evidence: String, (site, lane): Site) -> Assertion {
    Assertion { id: id.into(), pass, evidence, owner: lane.into(), site: site.into() }
}
