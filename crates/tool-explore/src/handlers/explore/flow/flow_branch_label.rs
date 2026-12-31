use super::super::rendering::read_explore_file;
use super::{branch_guard_label, branch_guards_in_source, branch_rules_for};
use ::server_core::projects::ProjectHandle;
use ::shared::Edge;
use ::shared::FileRecord;
use ::shared::FileSourceError;
use ::shared::Node;
use ::tool_support::handlers::xiu::{path_read, PathRead};
use ::tool_support::folder::SparseTop;
use ::tool_support::project::IndexedProject;
pub(crate) fn flow_branch_label(
    project: &IndexedProject,
    top: &SparseTop,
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
    let text = match path_read(project, top, &caller.file_path) {
        PathRead::Unread(_) | PathRead::View(None) => return Ok(String::new()),
        PathRead::View(Some(bytes)) => String::from_utf8(bytes)
            .map_err(|e| format!("reading source `{}` as UTF-8: {e}", caller.file_path))?,
        PathRead::Folder => match unchanged_folder_text(project, top, &record)? {
            Some(text) => text,
            None => return Ok(String::new()),
        },
    };
    Ok(
        branch_guards_in_source(&text, &language, line, edge.column)?
            .iter()
            .map(branch_guard_label)
            .collect::<Result<Vec<_>, _>>()?
            .join(" && "),
    )
}

fn unchanged_folder_text(
    project: &IndexedProject,
    top: &SparseTop,
    record: &FileRecord,
) -> Result<Option<String>, String> {
    let Some(snapshot) = read_explore_file(project, top, &record.path)? else {
        return Ok(None);
    };
    if snapshot.stale {
        return Ok(None);
    }
    let path = ::graph::disk::path_within_root_in(project.file_source(), project.root(), &record.path)
        .ok_or_else(|| format!("unreadable branch source `{}`", record.path))?;
    let meta = project.file_source().metadata(&path).map_err(|e| match e {
        FileSourceError::Io(e) => e,
        e => format!("{e:?}"),
    })?;
    let unchanged = meta.size == record.size && meta.modified_at.unwrap_or(0) == record.modified_at;
    Ok(unchanged.then_some(snapshot.text))
}
