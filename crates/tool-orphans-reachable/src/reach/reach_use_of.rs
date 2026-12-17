//! `reach_use_of`: one counted use as a `by` entry (server spec rule 60).
//!
//! It reads the run's nodes, so it has no unit test: `zit_xiu_reachable_rust_calls` and
//! `zit_xiu_reachable_python_calls` (crates/tessera/tests/tools/xiu_reachable.rs) prove its call and test entries.

use tool_orphans_graph::cached_nodes;
use tool_orphans_rules::is_test;
use tool_orphans_graph::RunState;
use tool_orphans_rules::is_guess;
use tool_orphans_model::{IncomingUse};
use super::{use_kind, ReachUse};
use shared_model::NodeKind;
use graph_data::GraphError;
use tool_support_edges::TEST_PATH;

/// `u` as an entry: its source node, or None when the source is a file node (a use at file level); its file and
/// line; its kind, `test` when the source is a test (`is_test`, rule 58) or, at file level, when its file is a test
/// file (`TEST_PATH`); and whether `is_guess` calls it a guess. A source the index no longer holds reads as file
/// level, since no symbol is left to name (a pick: the spec is silent).
pub(super) fn reach_use_of(st: &mut RunState<'_>, u: &IncomingUse) -> Result<ReachUse, GraphError> {
    let source = cached_nodes(st, std::slice::from_ref(&u.source))?
        .pop()
        .filter(|n| n.kind != NodeKind::File.as_str());
    let by_test = match &source {
        Some(n) => is_test(st, n)?,
        None => TEST_PATH.is_match(&u.source_path),
    };
    Ok(ReachUse {
        source: source.map(|n| n.id),
        file: u.source_path.clone(),
        line: u.line,
        kind: use_kind(&u.kind, by_test),
        guess: is_guess(&u.kind, u.metadata.as_ref(), &u.source_path, &u.target_path),
    })
}
