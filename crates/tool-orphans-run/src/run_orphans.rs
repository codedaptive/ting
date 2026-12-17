//! `run_orphans`: one orphans call from its arguments to its answer, unrendered (fork index.ts `runOrphans`).

use super::orphans_completeness::orphans_completeness;
use super::{base_required, OrphansAnswer};
use tool_orphans_find::find_orphans;
use tool_orphans_model::{OrphansError, OrphansIo, OrphansStore};
use tool_orphans_freshness::{check_index_currency, currency_failure};
use crate::OrphansArgs;
use tool_orphans_report::OrphansOutput;
use source_api::SourceAccess;
use std::path::Path;
use graph_api::{FileReads, SyncReads};
use graph_data::GraphError;
use tool_support_folder::NotIndexedCounts;
use tool_support_arguments::format_refusal;
use tool_support_diff::{changed_files, ref_exists, ChangeStatus, ChangedSet};
use ccvcslib::{Revision, Vcs};

/// The fork's `runOrphans`: the checks before the index is read (`checked`), each failure answered with its
/// `Guidance` text; then index currency, whose failure is `ReadGuidance` with the unsynced paths as `used` and why its
/// query did not run (the index has not caught up with that many files); then `find_orphans`, its completeness
/// (`orphans_completeness`), and the report with its format (`json` for the format `json`), its `index_state` and
/// `stale_files` left empty for the caller that knows the state it was read from and the files that differ on disk.
/// `metadata` serves the last whole-tree walk's counts, and `unheld` the paths a sparse folder with no base does not
/// hold, by class; both are added to the `not-indexed` reason and the `DataFiles` count, the stored files classed
/// with the custom extensions of `root`'s scan config (`load_scan_config`); `root` also classes the stored over-size
/// files, which add to the `not-indexed` reason.
/// A search that cannot run or a name the text-mention check cannot settle is `ReadGuidance` (`✗ <message>`) with no
/// used paths and why its query did not run. Only a failed store read is an `Err`.
/// `io` builds the file reads and search from the merge base (the pre-image is read there): it is called once, with
/// the trimmed merge-base id, after every check has passed, and never when one fails.
pub fn run_orphans<'a>(
    vcs: &dyn Vcs,
    store: &dyn OrphansStore,
    files: &dyn FileReads,
    metadata: &dyn SyncReads,
    sources: &dyn SourceAccess,
    io: &dyn Fn(&Revision) -> Box<dyn OrphansIo + 'a>,
    root: &Path,
    args: &OrphansArgs,
    unheld: NotIndexedCounts,
) -> Result<OrphansAnswer, GraphError> {
    let (diff, merge_base, json) = match checked(vcs, root, args) {
        Ok(passed) => passed,
        Err(guidance) => return Ok(guidance),
    };
    let unsynced = check_index_currency(store, sources, root, &diff.files)?;
    if let Some(text) = currency_failure(&unsynced) {
        let noun = if unsynced.len() == 1 { "file" } else { "files" };
        let why = format!("the index has not caught up with {} {noun}", unsynced.len());
        return Ok(OrphansAnswer::ReadGuidance { text, why, used: unsynced });
    }
    let report = match find_orphans(store, &diff.files, io(&Revision(merge_base.clone())).as_ref()) {
        Ok(report) => report,
        Err(OrphansError::Store(err)) => return Err(err),
        Err(OrphansError::Search(msg)) => return Ok(not_run(&msg, format!("search cannot run: {msg}"))),
        Err(OrphansError::MentionSearchIncomplete(msg)) => {
            return Ok(not_run(&msg, "the text-mention check could not settle a name".into()))
        }
    };
    let overrides = sources.load_scan_config(root).overrides;
    let completeness = orphans_completeness(&report, store, files, metadata, Some(&overrides), root, sources, unheld)?;
    let output = OrphansOutput {
        basis: diff.basis,
        merge_base,
        report,
        completeness,
        index_state: Vec::new(),
        stale_files: Vec::new(),
    };
    Ok(OrphansAnswer::Report { output, json })
}

/// The checks before the index is read, in order: base given, format (`format_refusal`), base ref known, merge base,
/// diff read, and the changed lines of modified and renamed files read. The first that fails is its `Guidance`
/// answer; when all pass, the diff, the trimmed merge-base id and whether the format is `json`.
fn checked(vcs: &dyn Vcs, root: &Path, args: &OrphansArgs) -> Result<(ChangedSet, String, bool), OrphansAnswer> {
    // `base_required` answers `None` only for a present, non-empty base, so the default is never taken.
    let base = match base_required(args.base.as_deref()) {
        Some(line) => return Err(OrphansAnswer::Guidance(line.into())),
        None => args.base.as_deref().unwrap_or_default(),
    };
    let format = args.format.as_deref().unwrap_or("text");
    if format != "text" && format != "json" {
        return Err(OrphansAnswer::Guidance(format_refusal(Some(format))));
    }
    // An unknown base may be caused by a shallow CI checkout.
    if !ref_exists(vcs, root, base) {
        return Err(OrphansAnswer::Guidance(format!(
            "✗ base ref \"{base}\" is not in this checkout.\n  In CI, fetch enough history for the merge base: actions/checkout with `fetch-depth: 0`."
        )));
    }
    let merge_base = match vcs.common_ancestor(root, base) {
        Ok(Some(Revision(sha))) if !sha.trim().is_empty() => sha.trim().to_string(),
        _ => {
            return Err(OrphansAnswer::Guidance(format!(
                "✗ \"{base}\" and HEAD have no merge base in {}",
                root.display()
            )))
        }
    };
    let Some(diff) = changed_files(vcs, root, Some(base)) else {
        return Err(OrphansAnswer::Guidance(format!(
            "✗ could not read a diff in {} — is this a git repository?",
            root.display()
        )));
    };
    // Added files need no ranges; a modified or renamed file with unread ranges would be read as changed throughout.
    let unread = diff
        .files
        .iter()
        .any(|f| matches!(f.status, ChangeStatus::Modified | ChangeStatus::Renamed) && f.ranges_unread);
    if unread {
        return Err(OrphansAnswer::Guidance("✗ git could not read the changed lines of the diff (a very large diff can exceed the buffer the read allows), so no added symbol was checked; narrow the diff and run again".into()));
    }
    Ok((diff, merge_base, format == "json"))
}

/// Guidance after the read for a `find_orphans` error: `✗ <message>`, `why` its query did not run, no used paths.
fn not_run(message: &str, why: String) -> OrphansAnswer {
    OrphansAnswer::ReadGuidance { text: format!("✗ {message}"), why, used: Vec::new() }
}
