use serde_json::Value;

use super::super::freshness::split_raw;
use super::super::{exit_code, stdout_json, RuleOutcome, RuleVerdict};

use super::{compare_level, LineageRun};

const LINEAGE_OWNER: &str = "server crates/cli-index/src/status_command/lineage_json.rs:4";

pub fn judge_status_lineage(run: &LineageRun) -> Vec<RuleVerdict> {
    let branches: Vec<&str> = run.fact("branches").split_whitespace().collect();
    let prefix = format!("{}/", run.name);
    run.steps
        .iter()
        .filter_map(|(id, ting, _)| {
            let middle = id.strip_prefix(&prefix)?.strip_suffix("/status")?;
            let level = compare_level(id)
                .or_else(|| run.fact("levels").parse().ok())
                .filter(|level| *level >= 2)?;
            let answer = stdout_json(&split_raw(ting).stdout)?;
            Some(RuleVerdict {
                rule: 10,
                answer: format!("{prefix}lineage/{middle}"),
                line: None,
                outcome: lineage_outcome(&answer, exit_code(ting), level, &branches),
                owner: LINEAGE_OWNER.into(),
            })
        })
        .collect()
}

fn lineage_outcome(
    answer: &Value,
    exit: Option<&str>,
    level: usize,
    branches: &[&str],
) -> RuleOutcome {
    if exit != Some("0") {
        return RuleOutcome::NotRun(format!("status exit {}", exit.unwrap_or("none")));
    }
    let unread = answer["notReadInTime"].as_array();
    if unread.is_some_and(|parts| parts.iter().any(|part| part == "lineage")) {
        return RuleOutcome::NotRun("lineage not read in time".into());
    }
    match answer.get("lineage") {
        Some(Value::Null) => RuleOutcome::NotRun("lineage not read (registry)".into()),
        Some(Value::Array(entries)) => check_entries(answer, entries, level, branches)
            .map_or_else(RuleOutcome::Fail, |()| RuleOutcome::Pass),
        _ => RuleOutcome::Fail(format!("level {level}: no lineage array")),
    }
}

fn check_entries(
    answer: &Value,
    entries: &[Value],
    level: usize,
    branches: &[&str],
) -> Result<(), String> {
    let want = level - 1;
    let expected = branches
        .get(..want)
        .ok_or_else(|| format!("branches records {}, want {want}", branches.len()))?;
    if entries.len() != want {
        return Err(format!(
            "level {level}: lineage has {} entries, want {want} ({})",
            entries.len(),
            expected.join(" ")
        ));
    }
    entries.iter().enumerate().try_for_each(|(at, entry)| {
        check_entry(answer, entry, &expected[..=at])
            .map_err(|why| format!("level {level} entry {} {why}", at + 1))
    })
}

fn check_entry(answer: &Value, entry: &Value, path: &[&str]) -> Result<(), String> {
    let want = path[path.len() - 1];
    if entry["branch"] != want {
        return Err(format!("branch: {}, want {want}", text(&entry["branch"])));
    }
    check_parent(answer, &entry["parent"], path)?;
    for field in ["newest", "pinned"] {
        check_graph(&entry[field]).map_err(|why| format!("{field}{why}"))?;
    }
    match entry["inProgress"].get("id") {
        Some(id) if *id == entry["pinned"]["id"] => {
            Err(format!("pinned: is the inProgress graph {}", text(id)))
        }
        _ => Ok(()),
    }
}

fn check_parent(answer: &Value, parent: &Value, path: &[&str]) -> Result<(), String> {
    let [.., above, _] = path else {
        return if parent.is_null() {
            Ok(())
        } else {
            Err(format!("parent: {}, want null (trunk)", text(parent)))
        };
    };
    let graph = answer["indexState"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|layer| layer["folder"] == *above)
        .and_then(|layer| layer["graph"].as_str())
        .ok_or_else(|| format!("parent: no indexState graph for {above}"))?;
    if parent != graph {
        return Err(format!("parent: {}, want {graph} (graph of {above})", text(parent)));
    }
    Ok(())
}

fn check_graph(graph: &Value) -> Result<(), String> {
    match graph.get("id") {
        None | Some(Value::Null) => return Err(": no id".into()),
        Some(id) if id.as_u64().is_some_and(|n| n > 0) => {}
        Some(id) => return Err(format!(" id: {}, want a positive integer", text(id))),
    }
    if graph["commit"].as_str().is_none_or(str::is_empty) {
        return Err(": no commit".into());
    }
    if graph["state"] != "published" {
        return Err(format!(" state: {}, want published", text(&graph["state"])));
    }
    Ok(())
}

fn text(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), str::to_owned)
}
