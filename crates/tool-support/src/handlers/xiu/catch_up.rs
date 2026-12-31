use crate::checkpoint::BudgetedSync;
use crate::project::IndexedProject;
use ::server_core::projects::ProjectHandle;

pub fn catch_up(project: &IndexedProject, fresh: BudgetedSync<'_>) {
    let left = fresh.budget.left();
    if left.is_zero() {
        return;
    }
    let _ = fresh.sync.sync_within(project.root(), left);
}
