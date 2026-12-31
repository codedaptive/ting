use super::publish_generation::publish_generation;
use super::publish_graph::publish_graph;
use super::{Publication, PublishOutcome, Registry, RegistryStore};
use crate::StoreError;

impl Registry {
    pub fn publish(&self, publication: &Publication) -> Result<PublishOutcome, StoreError> {
        match publication {
            Publication::Graph { graph_id, branch_tips } => {
                self.transaction(|rows| publish_graph(rows, *graph_id, branch_tips))
            }
            Publication::Generation { key, generation, chain } => {
                let outcome = self.transaction(|rows| publish_generation(rows, key, *generation, chain))?;
                if outcome == PublishOutcome::Discarded {
                    self.discard_store(&RegistryStore::Generation {
                        key: key.clone(), generation: *generation,
                    })?;
                }
                Ok(outcome)
            }
        }
    }
}
