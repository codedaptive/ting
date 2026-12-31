use std::time::Duration;

use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::FreshSync;
use ::shared::git::default_vcs;

use super::synced_fresh_wait::synced_fresh_wait;
use super::{checkpoint_of_wait, measure_pending, AnswerCheckpoint, FreshBudget};
use crate::project::IndexedProject;

const POLL_MS: u64 = 250;

pub fn fresh_checkpoint(
    project: &IndexedProject,
    fresh_sync: Option<&dyn FreshSync>,
    budget: FreshBudget,
) -> AnswerCheckpoint {
    let root = ProjectHandle::root(project);
    let wait = synced_fresh_wait(
        root,
        &mut || measure_pending(project),
        fresh_sync,
        u64::try_from(budget.left().as_millis()).unwrap_or(u64::MAX),
        POLL_MS,
        &|| u64::try_from(budget.started.elapsed().as_millis()).unwrap_or(u64::MAX),
        &mut |ms| std::thread::sleep(Duration::from_millis(ms)),
    );
    checkpoint_of_wait(root, &default_vcs(), wait)
}
