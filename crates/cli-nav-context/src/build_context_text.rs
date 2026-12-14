//! The context text for one task, composed from the tools lane's context pieces with their own defaults
//! (`ContextBuilder.buildContext`, `context/index.ts:284-351` at `4fdda779`).

use tool_protocol::ProjectHandle;
use ::tool_explore::explore::context::{
    build_call_paths_section, build_low_confidence_note, build_task_context, find_relevant_context,
    format_context_as_json, format_context_as_markdown, BuildContextOptions, FindRelevantContextOptions,
};
use ::shared::FileRecord;
use ::tool_node::handlers::node::node_code;
use ::tool_support::completeness::used_records;

/// The task's context as JSON, or as markdown followed by the call-path section and, when retrieval matched
/// mostly common words, the low-confidence note; with the records (`used_records`) of the files it names: its
/// entry points', subgraph nodes' and code blocks' files. `max_nodes` of `None` keeps the retrieval's default.
/// Run inside the answer's one-state read (`ProjectHandle::read_state`), which reports a store error the reads
/// left in the graph's error slot.
pub(super) fn build_context_text(
    project: &dyn ProjectHandle,
    task: &str,
    max_nodes: Option<usize>,
    include_code: bool,
    json: bool,
) -> Result<(String, Vec<FileRecord>), String> {
    let defaults = FindRelevantContextOptions::default();
    let relevant = find_relevant_context(
        project,
        task,
        &FindRelevantContextOptions { max_nodes: max_nodes.unwrap_or(defaults.max_nodes), ..defaults },
    )?;
    let context = build_task_context(
        task,
        relevant.subgraph,
        &BuildContextOptions { include_code, ..Default::default() },
        &mut |node| Ok(node_code(project, node)),
    )?;
    let paths: Vec<String> = context
        .entry_points
        .iter()
        .map(|n| n.file_path.clone())
        .chain(context.subgraph.nodes().iter().map(|n| n.file_path.clone()))
        .chain(context.code_blocks.iter().map(|b| b.file_path.clone()))
        .collect();
    let used = used_records(project, paths.iter().map(String::as_str));
    if json {
        return Ok((format_context_as_json(&context)?, used));
    }
    // The generated-file check reads the store once for these paths (`context/index.ts:338-342`); a file it cannot
    // load reads as not generated, its store error left in the graph's error slot for the one-state read.
    let markdown = format_context_as_markdown(&context, &*graph_lookup::generated_files(project.graph(), &paths, |error| project.record_error(error)));
    let note = if relevant.low_confidence {
        build_low_confidence_note(&context.entry_points)
    } else {
        String::new()
    };
    Ok((format!("{markdown}{}{note}", build_call_paths_section(&context.subgraph)), used))
}
