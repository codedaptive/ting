use std::path::Path;

use super::super::hold_key::HoldKey;
use super::super::service_shared::ServiceShared;
use super::super::store_use::StoreUse;
use super::step_outcome_of::step_outcome_of;
use super::StepOutcome;

pub(super) fn truncate_wal_step(shared: &ServiceShared, root: &str, folder: Option<&str>) -> StepOutcome {
    match StoreUse::take(shared, &HoldKey::of(Path::new(root), folder), "maintenance's WAL truncate") {
        Some(store) => step_outcome_of(store.truncate_wal()),
        None => StepOutcome::Failed(format!("{root} is not held for writing by the index builder")),
    }
}
