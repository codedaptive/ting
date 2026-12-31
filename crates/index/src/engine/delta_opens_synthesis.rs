use ::resolve::synthesis::{alias_may_name, is_jsx_child_candidate};
use ::shared::Node;
use ::store::{NodeReads, StoreError, TopLevelSignatureReads};

pub(crate) fn delta_opens_synthesis<S: NodeReads + TopLevelSignatureReads>(
    store: &S,
    changed: &[String],
    delta: &[String],
) -> Result<bool, StoreError> {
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
