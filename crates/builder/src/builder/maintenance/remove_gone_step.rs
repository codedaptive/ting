use std::path::PathBuf;

use super::super::hold_index_file::hold_index_file;
use super::super::hold_key::HoldKey;
use super::super::hold_phase::HoldPhase;
use super::super::release_every_hold::release_every_hold;
use super::super::release_hold::release_hold;
use super::super::service_shared::ServiceShared;
use super::release_vanished_roots::release_vanished_roots;
use super::StepOutcome;
use crate::registry::sweep_worktrees;
use ::shared::git::default_vcs;

pub(super) fn remove_gone_step(shared: &ServiceShared) -> StepOutcome {
    let report = sweep_worktrees(&shared.options.state_dir, &default_vcs(), &|root| {
        release_every_hold(shared, root);
        Ok(())
    });
    for failure in &report.failures {
        shared.log(failure);
    }
    let held: Vec<(HoldKey, PathBuf)> = shared
        .lock()
        .holds
        .iter()
        .filter(|(_, hold)| hold.phase == HoldPhase::Held)
        .map(|(key, hold)| (key.clone(), hold_index_file(key, hold)))
        .collect();
    let released = release_vanished_roots(&held, &|key| {
        release_hold(shared, key, true);
    });
    let mut message =
        format!("tore down {} gone roots, released {} vanished held roots", report.torn.len(), released.len());
    if !report.failures.is_empty() {
        message.push_str(&format!("; kept for the next pass: {}", report.failures.join("; ")));
    }
    StepOutcome::Done(message)
}
