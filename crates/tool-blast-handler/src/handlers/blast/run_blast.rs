//! `run_blast`: one checked blast call's report.

use super::{BlastArgs, CheckedBlast};
use tool_blast_radius::{blast_radius, BlastReport};
use tool_support_edges::BlastStore;
use crate::focus::split_report_by_focus;
use graph_api::GraphError;

/// The fork's `runBlast` after its checks (blast/index.ts): the walk of `checked`'s diff to its depth (`strict` as
/// `args` asks), then the split into inside and outside the focus when the session has one. Only a failed store
/// read is an `Err`.
pub(crate) fn run_blast(
    store: &dyn BlastStore,
    checked: &CheckedBlast,
    args: &BlastArgs,
) -> Result<BlastReport, GraphError> {
    let diff = &checked.diff;
    let whole = blast_radius(store, diff.files.clone(), &diff.basis, checked.depth, args.strict)?;
    Ok(match &args.focus {
        Some(focus) => split_report_by_focus(whole, focus.prefixes.as_deref(), &focus.dirs),
        None => whole,
    })
}
