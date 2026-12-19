use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::hold_key::HoldKey;
use super::service_state::ServiceState;
use super::{LayerState, QueuePlace};
use crate::JobKind;

pub(super) struct StatusView {
    running: HashMap<HoldKey, Vec<Option<Arc<AtomicBool>>>>,
    failures: HashMap<HoldKey, String>,
    owed: HashSet<HoldKey>,
    opens: HashMap<HoldKey, QueuePlace>,
    builds: HashMap<HoldKey, QueuePlace>,
}

impl StatusView {
    pub(super) fn new(state: &ServiceState) -> Self {
        let mut view = Self {
            running: HashMap::new(),
            failures: state.layer_failures.clone(),
            owed: state.layer_builds_owed.clone(),
            opens: HashMap::new(),
            builds: HashMap::new(),
        };
        let queue = state.queue.state();
        for job in queue.running.into_iter().chain(queue.waiting) {
            let key = HoldKey { root: job.root, folder: job.folder };
            match job.kind {
                JobKind::Open => {
                    if let Some(place) = Self::queued_place(state, &job.id) {
                        view.opens.entry(key).or_insert(place);
                    } else {
                        view.running.entry(key).or_default().push(state.cancellations.get(&job.id).cloned());
                    }
                }
                JobKind::Seed | JobKind::ColdBuild => {
                    view.builds.entry(key).or_insert_with(|| Self::build_place(state, &job.id));
                }
                _ => {}
            }
        }
        view
    }

    pub(super) fn queued_place(state: &ServiceState, id: &str) -> Option<QueuePlace> {
        let all = state.queue.jobs_ahead(id)?;
        let cold_builds_ahead = state.queue.cold_builds_ahead(id).unwrap_or(0);
        Some(QueuePlace::Queued { jobs_ahead: all.saturating_sub(cold_builds_ahead), cold_builds_ahead })
    }

    pub(super) fn build_place(state: &ServiceState, id: &str) -> QueuePlace {
        if state.rebuild_jobs.contains(id) {
            return QueuePlace::NotQueued;
        }
        Self::queued_place(state, id).unwrap_or(QueuePlace::Running)
    }

    pub(super) fn layer_state(&self, key: &HoldKey) -> Option<LayerState> {
        if self.running.get(key).is_some_and(|flags| {
            flags.iter().any(|flag| !flag.as_ref().is_some_and(|flag| flag.load(Ordering::Acquire)))
        }) {
            return Some(LayerState::Running);
        }
        if let Some(message) = self.failures.get(key) {
            return Some(LayerState::Failed { message: message.clone() });
        }
        (self.opens.contains_key(key) || self.owed.contains(key)).then_some(LayerState::Queued)
    }

    pub(super) fn queue_place(&self, key: &HoldKey, overlay: bool) -> Option<QueuePlace> {
        if overlay {
            if let Some(place) = self.opens.get(key) {
                return Some(place.clone());
            }
        }
        self.builds.get(key).cloned()
    }
}
