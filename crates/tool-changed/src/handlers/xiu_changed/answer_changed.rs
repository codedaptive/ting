use super::{changed_json, refusal_words, relative_in_root};
use ::builder::{admit_paths, folder_key, PathAdmission};
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSyncError, PathsSyncRace, ToolResult};
use ::tool_support::checkpoint::BudgetedSync;
use ::tool_support::completeness::{used_records, Completeness};
use ::tool_support::handlers::xiu::NOT_READ;
use ::tool_support::handlers::{
    answer_json_in_one_state, error_result, one_state_json_with_folder, tool_failure, OneStateAnswer,
};
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};
use std::collections::HashMap;

const NO_BUILDER: &str = "No builder runs for this session, so Ting cannot re-read these paths; nothing was accepted. Ask again through the server.";

const CONTENDED: &str = "Another process is writing this index; ask again.";

type Asked = (String, Result<String, &'static str>);

pub fn answer_changed(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<BudgetedSync<'_>>,
    folder: Option<&str>,
) -> ToolResult {
    let Some(paths) = paths_arg(args) else {
        return error_result("paths must be a non-empty array of path strings");
    };
    let Some(fresh_sync) = fresh_sync else {
        return ToolResult::text(NO_BUILDER);
    };
    reread(project, fresh_sync, &admitted(project, &paths, folder))
}

fn admitted(project: &IndexedProject, paths: &[String], folder: Option<&str>) -> Vec<Asked> {
    let root = project.root();
    let asked: Vec<String> = paths
        .iter()
        .map(|path| relative_in_root(root, path))
        .collect();
    let admissions = admit_paths(root, &asked, folder_key(root, folder).as_deref());
    asked
        .into_iter()
        .zip(admissions)
        .map(|(path, admission)| {
            let sent = match admission {
                PathAdmission::Admitted(normal) => Ok(normal),
                PathAdmission::Refused(reason) => Err(refusal_words(reason)),
                PathAdmission::Undecided(_) => Err(NOT_READ),
            };
            (path, sent)
        })
        .collect()
}

fn reread(project: &IndexedProject, fresh: BudgetedSync<'_>, asked: &[Asked]) -> ToolResult {
    let sent: Vec<String> = asked
        .iter()
        .filter_map(|(_, sent)| sent.as_ref().ok().cloned())
        .collect();
    match fresh.sync.sync_paths_racing(project.root(), &sent, fresh.budget.left()) {
        PathsSyncRace::Done(Ok(sync)) => {
            let by_path: HashMap<_, _> = sync.refused
                .iter()
                .rev()
                .map(|refused| (refused.path.as_str(), refusal_words(refused.reason)))
                .collect();
            let refused = refusals(asked, |path| by_path.get(path).copied());
            let body = changed_json(&sync.accepted, &refused, sync.changed);
            answer_in_state(project, body, &sync.accepted)
        }
        PathsSyncRace::Done(Err(_)) | PathsSyncRace::StillRunning(_) if sent.is_empty() => {
            let refused = refusals(asked, |_| None);
            answer_in_state(project, changed_json(&[], &refused, 0), &[])
        }
        PathsSyncRace::Done(Err(FreshSyncError::LockContended(_))) => {
            let refused = refusals(asked, |_| Some(CONTENDED));
            answer_in_state(project, changed_json(&[], &refused, 0), &[])
        }
        PathsSyncRace::Done(Err(FreshSyncError::NoBuilder)) => ToolResult::text(NO_BUILDER),
        PathsSyncRace::Done(Err(FreshSyncError::Failed(message))) => ToolResult::text(format!(
            "The builder could not re-read these paths ({message}); nothing was accepted. Ask again."
        )),
        PathsSyncRace::StillRunning(_) => still_running(project, sent, &refusals(asked, |_| None)),
    }
}

fn refusals(asked: &[Asked], builder: impl Fn(&str) -> Option<&'static str>) -> Vec<(&str, &str)> {
    asked
        .iter()
        .filter_map(|(path, sent)| {
            let reason = match sent {
                Ok(sent) => builder(sent)?,
                Err(reason) => *reason,
            };
            Some((path.as_str(), reason))
        })
        .collect()
}

fn still_running(
    project: &IndexedProject,
    mut accepted: Vec<String>,
    refused: &[(&str, &str)],
) -> ToolResult {
    accepted.sort();
    accepted.dedup();
    let answer = changed_json(&accepted, refused, 0);
    let body = serde_json::to_string_pretty(&answer).unwrap_or_default();
    let read = project.read_state_counted(|_| {
        Ok(OneStateAnswer::Answer {
            body: body.clone(),
            tail: String::new(),
            completeness: Some(Completeness::default()),
            used: Vec::new(),
        })
    });
    match read {
        Ok((outcome, waiting)) => one_state_json_with_folder(outcome, &accepted, None, waiting),
        Err(error) => tool_failure(&error.to_string()),
    }
}

fn answer_in_state(project: &IndexedProject, body: Value, accepted: &[String]) -> ToolResult {
    answer_json_in_one_state(project, |project| OneStateAnswer::Answer {
        body: serde_json::to_string_pretty(&body).unwrap_or_default(),
        tail: String::new(),
        completeness: None,
        used: used_records(project, accepted.iter().map(String::as_str)),
    })
}

fn paths_arg(args: &Map<String, Value>) -> Option<Vec<String>> {
    let items = args
        .get("paths")?
        .as_array()
        .filter(|items| !items.is_empty())?;
    items
        .iter()
        .map(|item| {
            item.as_str()
                .filter(|path| !path.is_empty())
                .map(str::to_string)
        })
        .collect()
}
