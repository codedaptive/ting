//! Test-only hooks before native phases and after each candidate's classification has updated the counts.
//! Workers check for stop around pre-operation hooks. Completion callbacks may request stop but add no progress send or stop check.

use std::sync::Arc;

use super::count_change_core::CountPhase;
use super::measurement_stop::MeasurementStop;
use super::PendingChangeCounts;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeasurementPhase {
    Reader,
    Hashes,
    Discovery,
    Candidate(String),
    Classified(String, PendingChangeCounts),
}

pub type PhaseHook = Arc<dyn Fn(MeasurementPhase, &MeasurementStop) + Send + Sync>;

pub(super) fn observe(phase: CountPhase<'_>, stop: &MeasurementStop, hook: &Option<PhaseHook>) {
    let Some(hook) = hook else { return };
    let phase = match phase {
        CountPhase::Hashes => MeasurementPhase::Hashes,
        CountPhase::Discovery => MeasurementPhase::Discovery,
        CountPhase::Candidate(path) => MeasurementPhase::Candidate(path.into()),
        CountPhase::Classified(path, counts) => MeasurementPhase::Classified(path.into(), counts),
        CountPhase::Discovered => return,
    };
    hook(phase, stop);
}
