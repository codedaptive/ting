//! `orphans_text`: one orphans call's answer from its read arguments (fork index.ts `orphansToolHandler`'s body after
//! the arguments are read).

use super::render_orphans_answer::render_orphans_answer;
use super::OrphansArgs;
use tool_orphans_io::{search_project, OrphansIoOver};
use tool_orphans_run::{run_orphans, OrphansAnswer};
use tool_orphans_model::{OrphansIo, SearchHits};
use tool_orphans_report::OrphansReport;
use tool_orphans_store::orphans_store_over;
use ::server_core::projects::ProjectHandle;
use shared_git::default_vcs;
use ::store::{EdgeReads, FileReads, NodeReads, ReferenceReads, StateRead, StoreError, SyncReads};
use ::tool_support::completeness::{stale_files, unheld_paths, used_records, NotIndexedCounts};
use ::tool_support::handlers::{one_state_json, one_state_text, stale_layer_read};
use ::tool_support::project::IndexedProject;
use std::path::Path;
use ccvcslib::{Revision, Vcs};

/// Runs `run_orphans` on the opened project within one state of its index (`IndexedProject::read_state`,
/// SPEC-codegraph-server rule 54), with the index records of the files the report lists, or of the paths guidance
/// given after the read used, then renders the answer (`render_orphans_answer`) with those files that differ on disk
/// and the states it was read from. When an index layer is not caught up over its base's new revision
/// (`stale_layer_read`, asked after the read whatever it gave; rule 11), the answer is instead
/// `stale_layer_answer`'s guidance with its `not-run` completeness and the stack's states, as text or JSON. Returns
/// the text or JSON object (guidance included), or `Err` only for a failed store read that is not a stale layer. The
/// pre-image is read from the program's `Vcs` at the merge base, the sources from the project's files, the mentions
/// through the indexed-text search. Public so the CLI can print the answer, or `✗ <message>` on a store failure, as
/// the fork's CLI does (extension.ts:58-60 at 4fdda779).
pub fn orphans_text(project: &IndexedProject, args: &OrphansArgs) -> Result<String, StoreError> {
    let json = args.format.as_deref() == Some("json");
    let outcome = project.read_state(|p| {
        let search = |pattern: &str, max_hits: usize| search_project(p, pattern, max_hits);
        let answer = orphans_text_over(&default_vcs(), p.graph().store(), &search, p.root(), args, unheld_paths(p))?;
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

/// `orphans_text`'s answer over any version control, store reads and text search: the seam the unit tests drive over
/// fakes. `reads` serves the orphan queries, the index-currency file reads and the walk counts' metadata; `unheld` is
/// the paths the project's sparse folder does not hold, by class, passed to `run_orphans`.
pub(super) fn orphans_text_over<R: NodeReads + EdgeReads + ReferenceReads + FileReads + SyncReads>(
    vcs: &dyn Vcs,
    reads: &R,
    search: &dyn Fn(&str, usize) -> Result<SearchHits, String>,
    root: &Path,
    args: &OrphansArgs,
    unheld: NotIndexedCounts,
) -> Result<OrphansAnswer, StoreError> {
    let io = |merge_base: &Revision| -> Box<dyn OrphansIo + '_> {
        Box::new(OrphansIoOver { vcs, root, merge_base: merge_base.clone(), search })
    };
    run_orphans(vcs, &orphans_store_over(reads), reads, reads, &io, root, args, unheld)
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
