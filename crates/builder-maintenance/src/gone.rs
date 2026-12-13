use builder_folder::index_folder;
use builder_holds::{release_every_hold, release_hold, HoldKey, HoldPhase, ServiceShared};
use builder_protocol::StepOutcome;
use builder_registry::sweep_worktrees;
use shared::git::default_vcs;
use std::path::Path;
use store::location::database_path_in;

/// The fork's `runHousekeepingPass` for the index builder: `sweep_worktrees` over the service's registry, releasing
/// each root it tears down from this builder's own holds in every folder (`release_every_hold`; the machine server
/// lets go of its own handles), then `release_vanished_roots` over the holds the builder has open, by root and folder
/// (`release_hold` of each vanished one): holds `Held` and not closed, owned or not. A hold still opening (a cold build queued for a root with no index yet) is not let go. Never fails: `Done`
/// with both counts, and each teardown failure, logged and appended after `; kept for the next pass: `, leaves its
/// root for the next window.
pub(crate) fn remove_gone_step(shared: &ServiceShared) -> StepOutcome {
    let report = sweep_worktrees(&shared.options.state_dir, &default_vcs(), &|root| {
        release_every_hold(shared, root);
        Ok(())
    });
    for failure in &report.failures {
        shared.log(failure);
    }
    let held: Vec<HoldKey> = shared
        .lock()
        .holds
        .iter()
        .filter(|(_, hold)| hold.phase == HoldPhase::Held && !hold.closed)
        .map(|(key, _)| key.clone())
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

/// The fork's `releaseVanishedRoots`, one hold per root and folder: calls `release` on each key in `held` whose root
/// folder, or whose index database in the key's folder, no longer exists (another process tore it down, the worktree
/// was removed, or it was deleted by hand), one at a time, and returns those keys in `held`'s order. A root's hold in
/// another folder whose database is still there is kept. Deletes nothing.
pub(crate) fn release_vanished_roots(held: &[HoldKey], release: &dyn Fn(&HoldKey)) -> Vec<HoldKey> {
    held.iter().filter(|key| index_vanished(key)).inspect(|key| release(key)).cloned().collect()
}

/// The fork's `indexVanished`: the root, or its index database in the key's folder, does not exist.
fn index_vanished(key: &HoldKey) -> bool {
    let root = Path::new(&key.root);
    !root.exists() || !database_path_in(root, index_folder(key.folder.as_deref()).as_deref()).exists()
}
