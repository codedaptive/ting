//! `Completeness::add`.

use crate::{Completeness, CompletenessReason};

impl Completeness {
    /// Adds a reason; `None` (what `reason_details` gives for a reason that does not apply) adds nothing.
    pub fn add(&mut self, reason: Option<CompletenessReason>) {
        self.reasons.extend(reason);
    }
}
