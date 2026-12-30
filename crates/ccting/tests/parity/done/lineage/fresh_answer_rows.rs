use serde_json::Value;

use super::super::freshness::split_raw;
use super::super::stdout_json;
use super::super::RuleOutcome::{self, Fail, Pass};
use super::{LineageRun, LEVEL_QUERIES};

pub fn fresh_answer_rows(run: &LineageRun) -> [Result<RuleOutcome, String>; 2] {
    [answers(run), own_commit(run)]
}

fn fresh_prefix(run: &LineageRun) -> Result<String, String> {
    let levels: usize = run
        .known("shape_levels")?
        .parse()
        .map_err(|_| "shape_levels is not a number".to_owned())?;
    Ok(format!("{}/level-{}/head-fresh/", run.name, levels + 1))
}

fn answers(run: &LineageRun) -> Result<RuleOutcome, String> {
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

fn own_commit(run: &LineageRun) -> Result<RuleOutcome, String> {
    let prefix = fresh_prefix(run)?;
    let (root, commit) = (run.known("fresh_root")?, run.known("fresh_commit")?);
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
