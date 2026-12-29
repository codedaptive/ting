use super::super::{answer_value, RuleOutcome};

use super::index_state_layers;

pub fn state_failure(ting: &str, levels: usize, is_status: bool) -> Option<RuleOutcome> {
    if is_status
        && answer_value(ting)["notReadInTime"]
            .as_array()
            .is_some_and(|parts| parts.iter().any(|part| part == "indexState"))
    {
        return Some(RuleOutcome::NotRun("indexState not read in time".into()));
    }
    index_state_layers(ting, levels).err().map(RuleOutcome::Fail)
}
