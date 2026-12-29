use super::render_orphans_answer::render_orphans_answer;
use super::OrphansArgs;
use crate::io::{search_project, OrphansIoOver};
use crate::orphans::{run_orphans, OrphansAnswer, OrphansIo, SearchHits};
use crate::report::OrphansReport;
use crate::store::orphans_store_over;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use ::shared::FileSource;
use ::store::{EdgeReads, FileReads, NodeReads, ReferenceReads, StateRead, StoreError, SyncReads};
use ::tool_support::completeness::{stale_records_with, unheld_paths, used_records, NotIndexedCounts};
use ::tool_support::folder::{sparse_top_of, view_file_bytes};
use ::tool_support::handlers::{one_state_json, one_state_text, stale_layer_read};
use ::tool_support::project::IndexedProject;
use std::path::Path;
use vcs::{Revision, Vcs};

pub fn orphans_text(project: &IndexedProject, args: &OrphansArgs) -> Result<String, StoreError> {
    let json = args.format.as_deref() == Some("json");
    let top = sparse_top_of(&default_vcs(), project.root());
    let outcome = project.read_state_counted(|p| {
        let read = |path: &str| view_file_bytes(p, &top, path).ok().flatten();
        let search = |pattern: &str, max_hits: usize| search_project(p, pattern, max_hits);
        let answer = orphans_text_over(
            &default_vcs(),
            p.graph().store(),
            p.file_source(),
            &read,
            &search,
            p.root(),
            args,
            unheld_paths(p),
        )?;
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
    let (outcome, waiting) = outcome?;
    let (outcome, stale) = match outcome {
        StateRead::Read { value: (value, used), states } => (
            StateRead::Read { value, states },
            stale_records_with(project.file_source(), project.root(), &top, &used),
        ),
        StateRead::Unsettled { states } => (StateRead::Unsettled { states }, Vec::new()),
    };
    Ok(render_orphans_answer(outcome, &stale, json, waiting))
}

pub(super) fn orphans_text_over<R: NodeReads + EdgeReads + ReferenceReads + FileReads + SyncReads>(
    vcs: &dyn Vcs,
    reads: &R,
    files: &dyn FileSource,
    read: &dyn Fn(&str) -> Option<Vec<u8>>,
    search: &dyn Fn(&str, usize) -> Result<SearchHits, String>,
    root: &Path,
    args: &OrphansArgs,
    unheld: NotIndexedCounts,
) -> Result<OrphansAnswer, StoreError> {
    let io = |merge_base: &Revision| -> Box<dyn OrphansIo + '_> {
        Box::new(OrphansIoOver { vcs, root, read, merge_base: merge_base.clone(), search })
    };
    run_orphans(vcs, &orphans_store_over(reads), reads, reads, files, &io, root, args, unheld)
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
