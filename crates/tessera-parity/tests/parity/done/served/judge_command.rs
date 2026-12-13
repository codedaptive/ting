//! Done 7's verdict on one command run plain and under the profile that denies the index.
use super::{CommandClass, CommandRow, SideRun};
use crate::done::vcs::owning_lane;
use crate::done::{RuleOutcome, RuleVerdict};

/// Rule 39's verdict on `row`, answer the row's id, owner the zone that owns the row's site and the site. In order:
/// NOT RUN when the unsandboxed stdout does not hold the row's expected text, whitespace ignored on both sides so
/// pretty and compact JSON match alike (the command never reached the index, so the denial proves nothing); FAIL
/// when a sandboxed stderr line says `operation not permitted` or `permission denied` (any case), quoting the first
/// such line; FAIL when the exit codes differ; for a `same` row, FAIL at the first stdout line that differs; else
/// PASS.
/// A `not-run` row is never judged here: run_done_7 gives it NOT RUN with its reason, and an `exit` or `fresh` row is
/// judged without its stdout.
pub fn judge_command(row: &CommandRow, plain: &SideRun, sandboxed: &SideRun) -> RuleVerdict {
    RuleVerdict {
        rule: 39,
        answer: row.id.clone(),
        line: None,
        outcome: outcome(row, plain, sandboxed),
        owner: command_owner(&row.site),
    }
}

/// `<lane> <site>`, the lane owning the site's path; run_done_7 names a NOT RUN row's owner the same way.
pub(super) fn command_owner(site: &str) -> String {
    let path = site.rsplit_once(':').map_or(site, |(path, _)| path);
    format!("{} {site}", owning_lane(path))
}

fn outcome(row: &CommandRow, plain: &SideRun, sandboxed: &SideRun) -> RuleOutcome {
    if let Some(token) = row
        .expect
        .as_deref()
        .filter(|token| !squeeze(&plain.stdout).contains(&squeeze(token)))
    {
        return RuleOutcome::NotRun(format!(
            "the unsandboxed answer does not hold `{token}`, so the command did not reach the index and the sandbox \
             proves nothing"
        ));
    }
    let denied = |line: &&str| {
        let line = line.to_lowercase();
        line.contains("operation not permitted") || line.contains("permission denied")
    };
    if let Some(line) = sandboxed.stderr.lines().find(denied) {
        return RuleOutcome::Fail(format!("the CLI process was denied the index: `{}`", line.trim()));
    }
    if plain.code != sandboxed.code {
        return RuleOutcome::Fail(format!("exit {} under the profile, {} without it", sandboxed.code, plain.code));
    }
    if row.class == CommandClass::Same && plain.stdout != sandboxed.stdout {
        let (number, line) = first_difference(&plain.stdout, &sandboxed.stdout);
        return RuleOutcome::Fail(format!("stdout differs from the unsandboxed answer at line {number}: `{line}`"));
    }
    RuleOutcome::Pass
}

/// `text` with every whitespace character removed.
fn squeeze(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// The 1-based number of the first `\n`-separated line where two different texts part, and the sandboxed text's
/// line there, or `(end)` when it has none.
fn first_difference<'a>(plain: &str, sandboxed: &'a str) -> (usize, &'a str) {
    let (mut plain, mut sandboxed) = (plain.split('\n'), sandboxed.split('\n'));
    let mut number = 1;
    loop {
        match (plain.next(), sandboxed.next()) {
            (left, right) if left != right => return (number, right.unwrap_or("(end)")),
            (None, None) => return (number, "(end)"),
            _ => number += 1,
        }
    }
}
