use super::{CliCommandAnswer, CliCommandCall, CliCommandRequest};
use crate::projects::OpenProjects;
use std::path::PathBuf;
use std::sync::Arc;

pub trait CliCommand: Send + Sync {
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer;

    fn answer_with_fault_log(
        &self,
        call: &CliCommandCall<'_>,
        _log: Option<&dyn ::host_lock::fault_log::FaultLog>,
    ) -> CliCommandAnswer {
        self.answer(call)
    }

    fn exits_zero_with_guidance(&self) -> bool {
        false
    }

    fn answers_without_builder(&self) -> bool {
        false
    }

    fn picks_its_own_index(&self) -> bool {
        false
    }

    fn asks_for_json(&self, _request: &CliCommandRequest) -> bool {
        false
    }

    fn gives_completeness(&self, _request: &CliCommandRequest) -> bool {
        false
    }

    fn own_index_root(&self, _request: &CliCommandRequest, _projects: &Arc<OpenProjects>) -> Option<PathBuf> {
        None
    }
}
