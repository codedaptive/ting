use serde_json::Value;

use super::super::freshness::split_raw;
use super::super::{exit_code, stdout_json, RuleOutcome, RuleVerdict};

use super::{compare_level, index_state_unread, LineageRun};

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
                outcome: lineage_outcome(&answer, ting, level, &branches),
                owner: LINEAGE_OWNER.into(),
            })
        })
        .collect()
}

fn lineage_outcome(answer: &Value, raw: &str, level: usize, branches: &[&str]) -> RuleOutcome {
    let exit = exit_code(raw);
    if exit != Some("0") {
        return RuleOutcome::NotRun(format!("status exit {}", exit.unwrap_or("none")));
    }
    if index_state_unread(raw, "lineage") {
        return RuleOutcome::NotRun("lineage not read in time".into());
    }
    match answer.get("lineage") {
        Some(Value::Null) => RuleOutcome::NotRun("lineage not read (registry)".into()),
        Some(Value::Array(entries)) => {
            let late = index_state_unread(raw, "indexState");
            let layers = answer["indexState"].as_array().filter(|_| !late);
            match check_entries(entries, layers.map_or(&[][..], Vec::as_slice), level, branches) {
                Err(why) => RuleOutcome::Fail(why),
                Ok(()) if late => RuleOutcome::NotRun("indexState not read in time".into()),
                Ok(()) => RuleOutcome::Pass,
            }
        }
        _ => RuleOutcome::Fail(format!("level {level}: no lineage array")),
    }
}

fn check_entries(
    entries: &[Value],
    layers: &[Value],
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
    entries.iter().zip(expected).enumerate().try_for_each(|(at, (entry, branch))| {
        let above = at.checked_sub(1).map(|up| {
            let name = expected[up];
            let layer = layers.iter().find(|layer| layer["folder"] == name);
            (name, layer.and_then(|layer| layer.get("graph")))
        });
        check_entry(entry, branch, above)
            .map_err(|why| format!("level {level} entry {} {why}", at + 1))
    })
}

fn check_entry(entry: &Value, want: &str, above: Option<(&str, Option<&Value>)>) -> Result<(), String> {
    if entry["branch"] != want {
        return Err(format!("branch: {}, want {want}", text(&entry["branch"])));
    }
    check_parent(&entry["parent"], above)?;
    for field in ["newest", "inProgress", "pinned"] {
        check_graph(&entry[field], field)
            .map_err(|why| format!("{field}{why}"))?;
    }
    match entry["inProgress"].get("id") {
        Some(id) if !id.is_null() && *id == entry["pinned"]["id"] => {
            Err(format!("pinned: is the inProgress graph {}", text(id)))
        }
        _ => Ok(()),
    }
}

fn check_parent(parent: &Value, above: Option<(&str, Option<&Value>)>) -> Result<(), String> {
    match above {
        None if parent.is_null() => Ok(()),
        None => Err(format!("parent: {}, want null (trunk)", text(parent))),
        Some((branch, Some(graph))) if parent != graph => Err(format!(
            "parent: {}, want {} (graph of {branch})",
            text(parent),
            text(graph)
        )),
        Some(_) if parent.is_null() || is_identity(parent) => Ok(()),
        Some(_) => Err(format!("parent: {}, want null or a 64-hex graph identity", text(parent))),
    }
}

fn check_graph(graph: &Value, field: &str) -> Result<(), String> {
    if graph.is_null() {
        return Ok(());
    }
    match graph.get("id") {
        None | Some(Value::Null) if field == "inProgress" && graph["state"] == "preparing" => {
            return Ok(());
        }
        None | Some(Value::Null) => return Err(": no id".into()),
        Some(id) if !is_identity(id) => {
            return Err(format!(" id: {}, want a 64-hex graph identity", text(id)));
        }
        Some(_) => {}
    }
    if field == "inProgress" {
        return Ok(());
    }
    if graph["commit"].as_str().is_none_or(str::is_empty) {
        return Err(": no commit".into());
    }
    if graph["state"] != "published" {
        return Err(format!(" state: {}, want published", text(&graph["state"])));
    }
    Ok(())
}

fn is_identity(value: &Value) -> bool {
    value.as_str().is_some_and(|digest| {
        digest.len() == 64 && digest.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })
}

fn text(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), str::to_owned)
}
