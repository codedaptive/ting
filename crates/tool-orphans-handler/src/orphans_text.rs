//! `orphans_text`: one orphans call's answer from its read arguments (fork index.ts `orphansToolHandler`'s body after
//! the arguments are read).

use super::render_orphans_answer::render_orphans_answer;
use super::OrphansArgs;
use tool_orphans_run::{run_orphans, OrphansAnswer};
use tool_orphans_model::{OrphansIo, OrphansStore};
use tool_orphans_report::OrphansReport;
use ::tool_protocol::ProjectHandle;
use store_types::StateRead;
use graph_api::GraphError;
use tool_support_state::{stale_files, used_records};
use tool_support_completeness::unheld_paths;
use tool_support_answers::{one_state_json, one_state_text, stale_layer_read};
use ccvcslib::{Revision, Vcs};

/// Runs `run_orphans` on the opened project within one state of its index (`ProjectHandle::read_state`,
/// SPEC-codegraph-server rule 54), with the index records of the files the report lists, or of the paths guidance
/// given after the read used, then renders the answer (`render_orphans_answer`) with those files that differ on disk
/// and the states it was read from. When an index layer is not caught up over its base's new revision
/// (`stale_layer_read`, asked after the read whatever it gave; rule 11), the answer is instead
/// `stale_layer_answer`'s guidance with its `not-run` completeness and the stack's states, as text or JSON. Returns
/// the text or JSON object (guidance included), or `Err` only for a failed store read that is not a stale layer. The
/// pre-image is read from the program's `Vcs` at the merge base, the sources from the project's files, the mentions
/// through the indexed-text search.
pub(super) fn orphans_text<'a>(
    project: &dyn ProjectHandle,
    args: &OrphansArgs,
    vcs: &dyn Vcs,
    store: &dyn OrphansStore,
    io: &dyn Fn(&Revision) -> Box<dyn OrphansIo + 'a>,
) -> Result<String, GraphError> {
    let json = args.format.as_deref() == Some("json");
    let outcome = project.read_state(|p| {
        let graph = p.graph();
        let answer = run_orphans(vcs, store, graph, graph, p.sources(), io, p.root(), args, unheld_paths(p))?;
        let used = match &answer {
            OrphansAnswer::Report { output, .. } => used_records(p, listed_paths(&output.report)),
            OrphansAnswer::ReadGuidance { used, .. } => used_records(p, used.iter().map(String::as_str)),
            OrphansAnswer::Guidance(_) => Vec::new(),
        };
        Ok((answer, used))
    });
    if let Some(guidance) = stale_layer_read(project, true) {
        let result = if json { one_state_json(guidance, &[]) } else { one_state_text(guidance, &[]) };
        return Ok(result.content[0].text.clone());
    }
    let (outcome, stale) = match outcome? {
        StateRead::Read { value: (value, used), states } => {
            (StateRead::Read { value, states }, stale_files(project.root(), &used))
        }
        StateRead::Unsettled { states } => (StateRead::Unsettled { states }, Vec::new()),
    };
    Ok(render_orphans_answer(outcome, &stale, json))
}

/// The paths of the files `report` lists, with repeats: the orphaned entries' files, then per guessed entry its own
/// file, its guess edges' source files, its unresolved references' files and its mentions' files.
pub(super) fn listed_paths(report: &OrphansReport) -> impl Iterator<Item = &str> {
    let entries = report.orphans.iter().map(|e| e.path.as_str());
    let guessed = report.guessed.iter().flat_map(|g| {
        std::iter::once(g.entry.path.as_str())
            .chain(g.edges.iter().map(|e| e.source_path.as_str()))
            .chain(g.unresolved.iter().map(|u| u.path.as_str()))
            .chain(g.mentions.iter().map(|m| m.path.as_str()))
    });
    entries.chain(guessed)
}
