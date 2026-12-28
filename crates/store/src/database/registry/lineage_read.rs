use super::{GraphRecord, LineageGraph, LineageNewest, LineageStep, OwnLayerKey, RegistryState, StoreState};

pub fn lineage_read(
    state: &RegistryState,
    own_layer: Option<&OwnLayerKey>,
    steps: &[LineageStep],
) -> Vec<LineageNewest> {
    let pins = own_layer.and_then(|key| {
        let layer = state.own_layers.iter().find(|layer| &layer.key == key)?;
        let current = layer.current_generation?;
        layer.generations.iter().find(|row| row.generation == current).map(|row| &row.pins)
    });
    steps
        .iter()
        .map(|step| {
            let pointer = state.branches.iter().find(|row| {
                row.repository == step.repository
                    && row.branch == step.branch
                    && row.parent == step.parent
                    && row.scope_digest == step.scope_digest
            });
            let graphs = state.graphs.iter().filter(|graph| {
                graph.repository == step.repository
                    && graph.parent == step.parent
                    && graph.scope_digest == step.scope_digest
            });
            LineageNewest {
                newest: pointer.and_then(|row| {
                    highest(graphs.clone().filter(|graph| {
                        !in_progress(graph) && graph.identity.as_ref() == Some(&row.identity)
                    }))
                }),
                in_progress: highest(
                    graphs.clone().filter(|graph| in_progress(graph) && graph.branches.contains(&step.branch)),
                ),
                pinned: pins.and_then(|pins| {
                    highest(graphs.filter(|graph| {
                        !in_progress(graph)
                            && graph.branches.contains(&step.branch)
                            && graph.identity.as_ref().is_some_and(|id| pins.contains(id))
                    }))
                }),
            }
        })
        .collect()
}

fn in_progress(graph: &GraphRecord) -> bool {
    matches!(graph.state, StoreState::Preparing | StoreState::Publishing)
}

fn highest<'a>(graphs: impl Iterator<Item = &'a GraphRecord>) -> Option<LineageGraph> {
    graphs.max_by_key(|graph| graph.graph_id).map(|graph| LineageGraph {
        graph_id: graph.graph_id,
        commit: graph.commit.clone(),
        state: graph.state.clone(),
    })
}
