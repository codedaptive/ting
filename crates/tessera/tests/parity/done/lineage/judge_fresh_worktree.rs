use super::super::RuleOutcome::{self, Fail, Pass};
use super::super::RuleVerdict;
use super::{fresh_answer_rows, fresh_job_rows, LineageRun};

const CALL_OWNER: &str = "server crates/server-host/src/protocol/cli_root.rs:127";
const NO_QUEUED_OWNER: &str = "recorded: no queued answer came before the folder was ready";
const QUERY_FAILED: &str = "not taken: query exit";
const JOB_OWNER: &str = "sync crates/builder/src/builder/request_layer_build.rs:31";
const ANSWERS_OWNER: &str = "parity crates/tessera/tests/parity/scenarios/lineage/level_compare.sh";
const STATE_OWNER: &str = "tools crates/tool-support/src/completeness/index_state_json.rs:18";

type Judged = Result<RuleOutcome, String>;

pub fn judge_fresh_worktree(run: &LineageRun) -> Vec<RuleVerdict> {
    let state = run.fact("fresh_worktree");
    if state.is_empty() || state.starts_with("not run") {
        return Vec::new();
    }
    let broke = run.facts.iter().any(|(key, _)| key == "broke");
    let status_fact = run.fact("fresh_status");
    let no_queued = status_fact.starts_with("not taken") && !status_fact.starts_with(QUERY_FAILED);
    let [open_job, no_full_build] = fresh_job_rows(run);
    let [answers, own_commit] = fresh_answer_rows(run);
    [
        ("first-call", 39, first_call(run), CALL_OWNER),
        (
            "status",
            39,
            status(run),
            if no_queued {
                NO_QUEUED_OWNER
            } else {
                CALL_OWNER
            },
        ),
        ("ready", 39, ready(run), CALL_OWNER),
        ("open-job", 11, open_job, JOB_OWNER),
        ("no-full-build", 11, no_full_build, JOB_OWNER),
        ("answers", 11, answers, ANSWERS_OWNER),
        ("own-commit", 53, own_commit, STATE_OWNER),
    ]
    .into_iter()
    .filter_map(|(part, rule, judged, owner)| {
        let outcome = match judged {
            Ok(outcome) => outcome,
            Err(_) if broke => return None,
            Err(missing) => Fail(missing),
        };
        let answer = format!("{}/fresh-worktree/{part}", run.name);
        Some(RuleVerdict {
            rule,
            answer,
            line: None,
            outcome,
            owner: owner.into(),
        })
    })
    .collect()
}

fn first_call(run: &LineageRun) -> Judged {
    Ok(
        match (
            run.known("fresh_first_call_exit")?,
            run.known("fresh_first_call_note")?,
        ) {
            ("75", "queued" | "building") => Pass,
            (exit, note) => Fail(format!(
                "first call exit {exit} with note {note}, want 75 with queued or building"
            )),
        },
    )
}

fn status(run: &LineageRun) -> Judged {
    Ok(match run.known("fresh_status")? {
        "taken exit 75" => Pass,
        value if value.starts_with(QUERY_FAILED) => Fail(format!("status {value}")),
        value if value.starts_with("not taken") => Pass,
        value => Fail(format!("status {value}, want taken exit 75")),
    })
}

fn ready(run: &LineageRun) -> Judged {
    let exit = run.known("fresh_ready_exit")?;
    if let Some(rest) = exit.strip_prefix("0 ") {
        return Ok(Fail(format!(
            "ready answer {rest}, want a parityLineage hit; answer in {}/fresh-worktree/probe.txt",
            run.name
        )));
    }
    if exit != "0" {
        return Ok(Fail(format!(
            "ready exit {exit}, want 0; answer in {}/fresh-worktree/probe.txt",
            run.name
        )));
    }
    let seconds = run.known("seconds_fresh_ready")?;
    if seconds.parse::<u64>().is_ok() {
        return Ok(Pass);
    }
    Ok(Fail(format!(
        "ready exit 0 after {seconds} seconds, want exit 0 after a whole number of seconds"
    )))
}
