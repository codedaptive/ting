use std::time::Instant;

pub(super) struct ResendOnce {
    pub(super) lost: String,
    pub(super) resent: bool,
    pub(super) lost_at: Option<Instant>,
}

impl ResendOnce {
    pub(super) fn new(lost: String) -> ResendOnce {
        ResendOnce { lost, resent: false, lost_at: None }
    }
}
