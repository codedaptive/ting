use super::super::RuleOutcome;

use super::{index_state_layers, index_state_unread};

pub fn state_failure(ting: &str, levels: usize, is_status: bool) -> Option<RuleOutcome> {
    if is_status && index_state_unread(ting, "indexState") {
        return Some(RuleOutcome::NotRun("indexState not read in time".into()));
    }
    index_state_layers(ting, levels).err().map(RuleOutcome::Fail)
}
