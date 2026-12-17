//! `delta_opens_synthesis`: whether the definitions a sync added open synthesis for files it did not touch.

use ::resolve_const_alias::alias_may_name;
use ::resolve_jsx_candidates::is_jsx_child_candidate;
use shared_model::Node;
use graph_api::{NodeReads, TopLevelSignatureReads};
use graph_data::GraphError;

/// Whether a definition the sync changed may be named from a file it did not touch (fork `4fdda779`,
/// `src/index.ts`:1259-1266): the nodes of the `changed` (added and modified) files whose names are in `delta`, true
/// when one is a JSX child candidate (`<Team />` in an unchanged file renders the `Team` this sync adds) or a const
/// alias may name one (`const late = fns.join` names the `join` it adds). The per-file check reads each changed file
/// on its own, and such a definition can match none of its patterns. A removed definition needs no check: a tag or
/// alias that named it had synthesized edges into its file. An empty `delta` is false without a read; a store error
/// is returned.
pub fn delta_opens_synthesis<S: NodeReads + TopLevelSignatureReads>(
    store: &S,
    changed: &[String],
    delta: &[String],
) -> Result<bool, GraphError> {
    if delta.is_empty() {
        return Ok(false);
    }
    let mut defined: Vec<Node> = Vec::new();
    for path in changed {
        defined.extend(
            store
                .nodes_by_file(path)?
                .into_iter()
                .filter(|n| delta.contains(&n.name)),
        );
    }
    if defined.iter().any(is_jsx_child_candidate) {
        return Ok(true);
    }
    alias_may_name(store, &defined)
}
