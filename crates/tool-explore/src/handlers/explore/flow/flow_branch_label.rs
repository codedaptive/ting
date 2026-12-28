use super::super::rendering::read_explore_file;
use super::{branch_guard_label, branch_guards_in_source, branch_rules_for};
use ::server_core::projects::ProjectHandle;
use ::shared::Edge;
use ::shared::FileSourceError;
use ::shared::Node;
use ::tool_support::handlers::xiu::left_out_flat;
use ::tool_support::project::IndexedProject;
pub(crate) fn flow_branch_label(
    project: &IndexedProject,
    caller: &Node,
    edge: &Edge,
) -> Result<String, String> {
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    let Some(line) = edge.line.filter(|&n| n > 0) else {
        return Ok(String::new());
    };
    let language = caller.language.to_string();
    if branch_rules_for(&language).is_none() {
        return Ok(String::new());
    }
    let record = project
        .graph()
        .store()
        .file_by_path(&caller.file_path)
        .map_err(|e| e.to_string())?;
    let Some(record) = record else {
        return Ok(String::new());
    };
    if left_out_flat(project, &caller.file_path) {
        return Ok(String::new());
    }
    let snapshot = read_explore_file(project, &caller.file_path)?;
    if snapshot.stale {
        return Ok(String::new());
    }
    let path = ::graph::disk::path_within_root_in(project.file_source(), project.root(), &caller.file_path)
        .ok_or_else(|| format!("unreadable branch source `{}`", caller.file_path))?;
    let meta = project.file_source().metadata(&path).map_err(|e| match e {
        FileSourceError::Io(e) => e,
        e => format!("{e:?}"),
    })?;
    if meta.size != record.size || meta.modified_at.unwrap_or(0) != record.modified_at {
        return Ok(String::new());
    }
    Ok(
        branch_guards_in_source(&snapshot.text, &language, line, edge.column)?
            .iter()
            .map(branch_guard_label)
            .collect::<Result<Vec<_>, _>>()?
            .join(" && "),
    )
}
