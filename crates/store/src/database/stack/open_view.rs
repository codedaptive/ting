use std::sync::Arc;

use super::view_lease::ViewLease;
use super::{open_stack_levels, LayerView, StackLayer, StackOpen, ViewOpen};
use crate::database::StoreError;
use crate::registry::{LeaseHolder, OwnLayerKey, Registry, ViewOutcome};

impl Registry {
    pub fn open_view(
        self: &Arc<Self>,
        key: &OwnLayerKey,
        holder: &LeaseHolder,
        chain: &[String],
        how: StackOpen,
    ) -> Result<ViewOpen, StoreError> {
        let view = match self.take_view(key, holder)? {
            ViewOutcome::Taken(view) => view,
            ViewOutcome::NoCurrentGeneration => return Ok(ViewOpen::NoCurrentGeneration),
            ViewOutcome::PinUnavailable { identity } => {
                return Ok(ViewOpen::PinUnavailable { identity });
            }
        };
        let lease = ViewLease {
            registry: self.clone(),
            holder: holder.clone(),
            view_id: view.view_id,
        };
        if chain.len() != view.graphs.len() {
            return Ok(ViewOpen::ChainMismatch { pins: view.graphs.len(), chain: chain.len() });
        }
        let mut layers = vec![StackLayer::Own { key: view.key.clone(), generation: view.generation }];
        layers.extend(view.graphs.iter().zip(chain).map(|(graph, branch)| StackLayer::Graph {
            identity: graph.identity.clone(),
            branch: branch.clone(),
        }));
        let levels = open_stack_levels(self, &layers, how)?;
        let top = levels.top();
        Ok(ViewOpen::Opened(LayerView { levels, top, view, _lease: lease }))
    }
}
