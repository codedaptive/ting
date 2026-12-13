//! `Completeness::is_complete`.

use crate::{Completeness, ReasonKind};

impl Completeness {
    /// True when no reason applies (SPEC-ting-server rule 45); the informational `DataFiles` count is not a reason.
    pub fn is_complete(&self) -> bool {
        self.reasons.iter().all(|reason| reason.kind == ReasonKind::DataFiles)
    }
}
