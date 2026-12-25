use ::store::layer_file::LayerBelow;
use ::store::registry::GraphRecord;
use ::watch_sync::WatchSyncError;

pub(super) fn graph_chain(graphs: &[GraphRecord], identity: &str) -> Result<Vec<LayerBelow>, WatchSyncError> {
    let mut chain = Vec::new();
    let mut next = Some(identity.to_string());
    while let Some(identity) = next {
        if chain.len() >= graphs.len() {
            return Err(WatchSyncError::Failed(format!("the graph registry's parents of {identity} form a loop")));
        }
        let graph = graphs
            .iter()
            .find(|graph| graph.identity.as_deref() == Some(identity.as_str()))
            .ok_or_else(|| WatchSyncError::Failed(format!("the graph registry records no graph {identity}")))?;
        chain.push(LayerBelow {
            depth: chain.len() as u32 + 1,
            identity,
            commit: graph.commit.clone(),
            scope_digest: graph.scope_digest.clone(),
        });
        next = graph.parent.clone();
    }
    Ok(chain)
}
