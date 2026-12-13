//! `counted_uses`: the incoming uses that count for a node (fork orphans.ts `counted`, `ownCounted`).

use super::span::inside_of;
use super::run_state::RunState;
use super::span::Span;
use super::swift_group::swift_group;
use super::type_kinds::TYPE_KINDS;
use tool_orphans_model::{IncomingUse, OrphanNode};

/// The uses of `n` from outside it (the own-span test); for a type, those of every node of its Swift group, each
/// tested against its own node. Reads the uses the run loaded.
pub fn counted_uses(st: &mut RunState<'_>, n: &OrphanNode) -> Vec<IncomingUse> {
    if !TYPE_KINDS.contains(&n.kind.as_str()) {
        return own_counted(st, n);
    }
    swift_group(st, n).iter().flat_map(|g| own_counted(st, g)).collect()
}

fn own_counted(st: &RunState<'_>, n: &OrphanNode) -> Vec<IncomingUse> {
    st.uses
        .get(&n.id)
        .into_iter()
        .flatten()
        .filter(|u| {
            let span = Span {
                start_line: u.source_start,
                start_column: u.source_start_column,
                end_line: u.source_end,
                end_column: u.source_end_column,
            };
            !inside_of(st, n, &u.source, &u.source_path, &span)
        })
        .cloned()
        .collect()
}
