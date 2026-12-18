use std::collections::HashMap;

use super::cold_build_slots::COLD_BUILD_SLOTS;
use super::slot_build::slot_build;
use super::{QueuedJob, Runner, MAINTENANCE_ROOT};

fn overlaps(a: &QueuedJob, b: &QueuedJob) -> bool {
    a.folder == b.folder
        && std::iter::once(&a.root)
            .chain(&a.also_roots)
            .any(|root| root == &b.root || b.also_roots.contains(root))
}

fn maintenance_blocked(job: &QueuedJob, waiting: &[QueuedJob], running: &[QueuedJob], now_ms: u64) -> bool {
    job.root == MAINTENANCE_ROOT
        && running.iter().chain(waiting.iter().filter(|other| other.not_before_ms <= now_ms))
            .any(|other| !other.kind.is_maintenance())
}

fn reserves_slot(
    job: &QueuedJob,
    runner: &Runner,
    running: &[QueuedJob],
    runners: &HashMap<String, Runner>,
    base_unfinished: &impl Fn(&QueuedJob) -> bool,
) -> bool {
    slot_build(job, runner)
        && !running.iter().any(|active| &runners[&active.id] == runner || overlaps(job, active))
        && !base_unfinished(job)
}

pub(super) fn pick_next(
    waiting: &[QueuedJob],
    running: &[QueuedJob],
    runners: &HashMap<String, Runner>,
    runner: &Runner,
    now_ms: u64,
    base_unfinished: impl Fn(&QueuedJob) -> bool,
) -> Option<usize> {
    let ready = |job: &QueuedJob| job.not_before_ms <= now_ms;
    let mut slots = running.iter().filter(|job| slot_build(job, &runners[&job.id])).count();
    let mut maintenance = None;
    for (index, job) in waiting.iter().enumerate().filter(|(_, job)| ready(job)) {
        let Some(other) = runners.get(&job.id) else { continue };
        if other != runner {
            slots += usize::from(reserves_slot(job, other, running, runners, &base_unfinished));
            continue;
        }
        if slot_build(job, runner) && slots >= COLD_BUILD_SLOTS {
            continue;
        }
        if running.iter().any(|active| overlaps(job, active)) || base_unfinished(job) {
            continue;
        }
        if !job.kind.is_maintenance() {
            return Some(index);
        }
        maintenance.get_or_insert(index);
    }
    let index = maintenance?;
    (!maintenance_blocked(&waiting[index], waiting, running, now_ms)).then_some(index)
}
