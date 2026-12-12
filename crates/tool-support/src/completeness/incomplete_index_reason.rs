use super::{CompletenessReason, ReasonKind};
use crate::text::thousands;

pub fn incomplete_index_reason(unfinished: usize, pending: usize) -> Option<CompletenessReason> {
    let detail = "the index's last build or sync did not finish, and a sync is finishing it";
    let detail = match pending {
        0 if unfinished == 0 => return None,
        0 => detail.to_string(),
        1 => format!("{detail}: 1 reference waits for resolution"),
        n => format!("{detail}: {} references wait for resolution", thousands(n)),
    };
    Some(CompletenessReason { kind: ReasonKind::IncompleteIndex, detail })
}
