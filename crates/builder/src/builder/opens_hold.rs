use super::hold_key::HoldKey;
use crate::{JobKind, QueuedJob};

pub(super) fn opens_hold(job: &QueuedJob, key: &HoldKey) -> bool {
    job.root == key.root
        && job.folder == key.folder
        && matches!(job.kind, JobKind::Open | JobKind::ColdBuild | JobKind::Seed)
}
