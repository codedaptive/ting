use serde_json::Value;

use crate::done::freshness::split_raw;
use crate::done::stdout_json;
use crate::done::RuleOutcome::{self, Fail, Pass};
use crate::done::RuleVerdict;

use super::{fresh_job_lines, LineageRun, LEVEL_QUERIES};

const CALL_OWNER: &str = "server crates/server-host/src/protocol/cli_root.rs:127";
const NO_QUEUED_OWNER: &str = "recorded: no queued answer came before the folder was ready";
const JOB_OWNER: &str = "sync crates/builder/src/builder/request_layer_build.rs:31";
const ANSWERS_OWNER: &str = "parity crates/tessera/tests/parity/scenarios/lineage/level_compare.sh";
const STATE_OWNER: &str = "tools crates/tool-support/src/completeness/index_state_json.rs:18";
const FULL_BUILDS: [&str; 3] = ["cold-build", "build-root-graph", "prepare-graph"];

type Judged = Result<RuleOutcome, String>;

pub fn judge_fresh_worktree(run: &LineageRun) -> Vec<RuleVerdict> {
    let state = run.fact("fresh_worktree");
    if state.is_empty() || state.starts_with("not run") {
        return Vec::new();
    }
    let broke = run.facts.iter().any(|(key, _)| key == "broke");
    let not_taken = run.fact("fresh_status").starts_with("not taken");
    [
        ("first-call", 39, first_call(run), CALL_OWNER),
        (
            "status",
            39,
            status(run),
            if not_taken {
                NO_QUEUED_OWNER
            } else {
                CALL_OWNER
            },
        ),
        ("ready", 39, ready(run), CALL_OWNER),
        ("open-job", 11, open_job(run), JOB_OWNER),
        ("no-full-build", 11, no_full_build(run), JOB_OWNER),
        ("answers", 11, answers(run), ANSWERS_OWNER),
        ("own-commit", 53, own_commit(run), STATE_OWNER),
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

fn known<'a>(run: &'a LineageRun, key: &str) -> Result<&'a str, String> {
    match run.fact(key) {
        "" => Err(format!("missing {key}")),
        value => Ok(value),
    }
}

fn first_call(run: &LineageRun) -> Judged {
    Ok(
        match (
            known(run, "fresh_first_call_exit")?,
            known(run, "fresh_first_call_note")?,
        ) {
            ("75", "queued" | "building") => Pass,
            (exit, note) => Fail(format!(
                "first call exit {exit} with note {note}, want 75 with queued or building"
            )),
        },
    )
}

fn status(run: &LineageRun) -> Judged {
    Ok(match known(run, "fresh_status")? {
        "taken exit 75" => Pass,
        value if value.starts_with("not taken") => Pass,
        value => Fail(format!("status {value}, want taken exit 75")),
    })
}

fn ready(run: &LineageRun) -> Judged {
    let (exit, seconds) = (
        known(run, "fresh_ready_exit")?,
        known(run, "seconds_fresh_ready")?,
    );
    if exit == "0" && seconds.parse::<u64>().is_ok() {
        return Ok(Pass);
    }
    Ok(Fail(format!(
        "ready exit {exit} after {seconds} seconds, want exit 0 after a whole number of seconds"
    )))
}

fn fresh_jobs(run: &LineageRun) -> Result<Vec<(&str, &str, &str)>, String> {
    let jobs = fresh_job_lines(run);
    if jobs.is_empty() {
        return Err("missing fresh_job".into());
    }
    Ok(jobs)
}

fn open_job(run: &LineageRun) -> Judged {
    let (jobs, fresh_root) = (fresh_jobs(run)?, known(run, "fresh_root")?);
    Ok(
        match jobs.into_iter().find(|(_, root, _)| *root == fresh_root) {
            Some(("open", _, _)) => Pass,
            Some((_, _, line)) => Fail(format!("the folder's first job is not open: {line}")),
            None => Fail(format!("no job start line for {fresh_root}")),
        },
    )
}

fn no_full_build(run: &LineageRun) -> Judged {
    let (jobs, common_dir) = (fresh_jobs(run)?, known(run, "fresh_common_dir")?);
    let parent_graph = jobs
        .iter()
        .position(|(kind, root, _)| *kind == "prepare-graph" && *root == common_dir);
    let full: Vec<&str> = jobs
        .into_iter()
        .enumerate()
        .filter(|(at, (kind, _, _))| FULL_BUILDS.contains(kind) && Some(*at) != parent_graph)
        .map(|(_, (_, _, line))| line)
        .collect();
    Ok(if full.is_empty() {
        Pass
    } else {
        Fail(format!("full build jobs: {}", full.join(", ")))
    })
}

fn fresh_prefix(run: &LineageRun) -> Result<String, String> {
    let levels: usize = known(run, "shape_levels")?
        .parse()
        .map_err(|_| "shape_levels is not a number".to_owned())?;
    Ok(format!("{}/level-{}/head-fresh/", run.name, levels + 1))
}

fn answers(run: &LineageRun) -> Judged {
    let prefix = fresh_prefix(run)?;
    let missing: Vec<String> = LEVEL_QUERIES
        .iter()
        .map(|query| format!("{prefix}{query}"))
        .filter(|id| !run.steps.iter().any(|(step, _, _)| step == id))
        .collect();
    if missing.is_empty() {
        return Ok(Pass);
    }
    Err(format!("no answer: {}", missing.join(", ")))
}

fn own_commit(run: &LineageRun) -> Judged {
    let prefix = fresh_prefix(run)?;
    let (root, commit) = (known(run, "fresh_root")?, known(run, "fresh_commit")?);
    let mut judged = false;
    let mut wrong = Vec::new();
    for (step, ting, _) in &run.steps {
        let Some(query) = step.strip_prefix(prefix.as_str()) else {
            continue;
        };
        let answer = stdout_json(&split_raw(ting).stdout).unwrap_or(Value::Null);
        if !answer["indexState"].is_array() {
            continue;
        }
        judged = true;
        let [folder, revision] = ["folder", "revision"]
            .map(|field| answer["indexState"][0][field].as_str().unwrap_or("none"));
        if folder != root || revision != commit {
            wrong.push(format!("{query}: folder {folder} revision {revision}"));
        }
    }
    if !judged {
        let why = "no answer names its state".to_owned();
        return if answers(run).is_ok() {
            Ok(Fail(why))
        } else {
            Err(why)
        };
    }
    Ok(if wrong.is_empty() {
        Pass
    } else {
        Fail(wrong.join(", "))
    })
}
