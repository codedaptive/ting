use super::{CliCommandAnswer, CliCommandCall, CliCommandRequest};
use std::path::PathBuf;

pub trait CliCommand: Send + Sync {
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer;

    fn answers_without_builder(&self) -> bool {
        false
    }

    fn picks_its_own_index(&self) -> bool {
        false
    }

    fn asks_for_json(&self, _request: &CliCommandRequest) -> bool {
        false
    }

    fn own_index_root(&self, _request: &CliCommandRequest) -> Option<PathBuf> {
        None
    }
}
