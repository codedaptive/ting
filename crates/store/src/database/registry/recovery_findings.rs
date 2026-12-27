use std::path::Path;

use super::finished::finished;
use super::is_publishing_duplicate::is_publishing_duplicate;
use super::matches_generation::matches_generation;
use super::unnamed_files::unnamed_files;
use super::{OwnLayerKey, RecoveryFinding, Registry, RegistryState, RegistryStore, StoreState};
use crate::database::base::read_store_file::read_store_file;
use crate::identity::RecordedIdentity;
use crate::location::graph_file_path;
use crate::StoreError;

impl Registry {
    pub fn recovery_findings(&self) -> Result<Vec<RecoveryFinding>, StoreError> {
        let state = self.read()?;
        let mut findings = Vec::new();
        for graph in &state.graphs {
            let store = RegistryStore::Graph(graph.graph_id);
            if is_publishing_duplicate(&state, graph) {
                findings.push(RecoveryFinding::PublishingDuplicate { store });
                continue;
            }
            let identity = graph.identity.as_deref();
            findings.extend(finding(&graph.state, store, || {
                identity.is_some_and(|id| {
                    let path = graph_file_path(&self.state_dir, id);
                    matches_file(&path, &graph.state, |record| {
                        matches!(record, RecordedIdentity::Graph { identity, .. } if identity == id)
                    })
                })
            }, || pinned_by(&state, identity)));
        }
        for layer in &state.own_layers {
            let key = &layer.key;
            for own in &layer.generations {
                let store = RegistryStore::Generation { key: key.clone(), generation: own.generation };
                findings.extend(finding(&own.state, store, || {
                    matches_file(&own.file, &own.state, |identity| {
                        matches_generation(identity, key, own.generation)
                    })
                }, Vec::new));
            }
        }
        findings.extend(unnamed_files(&self.state_dir, &state, None)?.into_values());
        Ok(findings)
    }
}

fn matches_file(
    path: &Path, state: &StoreState, matches: impl FnOnce(&RecordedIdentity) -> bool,
) -> bool {
    let Ok(record) = read_store_file(path) else { return false };
    if *state == StoreState::Publishing {
        return finished(&record, matches);
    }
    record.recorded.as_ref().is_some_and(matches)
}

fn finding(
    state: &StoreState, store: RegistryStore, matches_file: impl FnOnce() -> bool,
    pins: impl FnOnce() -> Vec<OwnLayerKey>,
) -> Option<RecoveryFinding> {
    Some(match state {
        StoreState::Preparing => RecoveryFinding::Preparing { store },
        StoreState::Retiring => RecoveryFinding::Retiring { store },
        StoreState::Publishing => {
            if matches_file() {
                RecoveryFinding::PublishingFinished { store }
            } else {
                RecoveryFinding::PublishingUnfinished { store }
            }
        }
        StoreState::Published => {
            if matches_file() {
                return None;
            }
            RecoveryFinding::MissingFile { store, pinned_by: pins() }
        }
    })
}

fn pinned_by(state: &RegistryState, identity: Option<&str>) -> Vec<OwnLayerKey> {
    state.own_layers.iter().filter(|layer| {
        layer.generations.iter().any(|own| {
            Some(own.generation) == layer.current_generation
                && own.pins.iter().any(|pin| Some(pin.as_str()) == identity)
        })
    }).map(|layer| layer.key.clone()).collect()
}
