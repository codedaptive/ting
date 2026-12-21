use super::WorkerBuilt;
use ::index::{IndexResult, ResolutionOutcome};

impl From<&IndexResult> for WorkerBuilt {
    fn from(result: &IndexResult) -> Self {
        Self {
            answer: result.into(),
            not_run_reason: match &result.resolution {
                ResolutionOutcome::NotRun { reason } => Some(reason.clone()),
                _ => None,
            },
        }
    }
}
