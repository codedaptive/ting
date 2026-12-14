//! `run_suspects`: the ranked suspects of checked arguments, and their report in the asked format.

use super::{SuspectsArgs, SuspectsFormat};
use tool_suspects_rank::{Suspect, SuspectOptions};
use tool_suspects_report::{format_suspects, suspects_json_text};
use tool_suspects_store::find_suspects;
use resolve_base_model::context::ResolutionContext;
use store::{EdgeReads, NodeReads, StoreError};

/// The body of the fork's `suspectsTool.handle` for checked `args`: the ranked suspects (`find_suspects`, at most
/// `limit` targets with at most `max_edges_per_target` edges each) and their report in `args.format`
/// (`format_suspects` or `suspects_json_text`), with no trailing newline. Only a failed store read is an `Err`. A
/// count past `usize::MAX` saturates, which lists everything there is.
pub fn run_suspects<R: NodeReads + EdgeReads>(
    reads: &R,
    context: &dyn ResolutionContext,
    args: &SuspectsArgs,
) -> Result<(Vec<Suspect>, String), StoreError> {
    let options = SuspectOptions {
        limit: args.limit.map(saturating_usize),
        max_edges_per_target: saturating_usize(args.max_edges_per_target),
    };
    let suspects = find_suspects(reads, context, &options)?;
    let report = match args.format {
        SuspectsFormat::Text => format_suspects(&suspects),
        SuspectsFormat::Json => suspects_json_text(&suspects),
    };
    Ok((suspects, report))
}

fn saturating_usize(count: u64) -> usize {
    usize::try_from(count).unwrap_or(usize::MAX)
}
