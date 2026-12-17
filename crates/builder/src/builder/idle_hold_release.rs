use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

use super::hold::Hold;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::release_hold::release_hold;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use crate::registry::{registered_project_of, PROJECT_FLAG_PINNED};

pub(super) fn idle_hold_release(shared: &ServiceShared, now_ms: u64) {
    let Some(timeout) = shared.options.timing.hold_idle_timeout else { return };
    let candidates = {
        let mut state = shared.lock();
        let busy = busy_keys(&state);
        let mut candidates = Vec::new();
        for (key, hold) in &mut state.holds {
            if expired(hold, busy.contains(key), now_ms, timeout) {
                candidates.push((key.clone(), hold.generation));
            }
        }
        candidates
    };
    for (key, generation) in candidates {
        if registered_project_of(&shared.options.state_dir, Path::new(&key.root))
            .is_some_and(|record| record.flags & PROJECT_FLAG_PINNED != 0)
        {
            continue;
        }
        {
            let mut state = shared.lock();
            let busy = busy_keys(&state).contains(&key);
            let Some(hold) = state.hold_mut(&key, generation) else { continue };
            if hold.idle_since_ms.is_none() || !expired(hold, busy, now_ms, timeout) {
                continue;
            }
        }
        release_hold(shared, &key, true);
        let folder = key.folder.map_or_else(String::new, |name| format!(" in {name}"));
        shared.log(&format!("Released idle hold of {}{folder}", key.root));
    }
}

fn busy_keys(state: &ServiceState) -> HashSet<HoldKey> {
    let queue = state.queue.state();
    let mut keys = HashSet::new();
    for job in queue.running.iter().chain(&queue.waiting) {
        for root in std::iter::once(&job.root).chain(&job.also_roots) {
            keys.insert(HoldKey { root: root.clone(), folder: job.folder.clone() });
        }
    }
    keys
}

fn expired(hold: &mut Hold, busy: bool, now_ms: u64, timeout: Duration) -> bool {
    if hold.closed || !matches!(hold.phase, HoldPhase::Held | HoldPhase::Foreign { .. }) {
        return false;
    }
    if busy {
        hold.idle_since_ms = None;
        return false;
    }
    if hold.open {
        return false;
    }
    match hold.idle_since_ms {
        Some(since) => Duration::from_millis(now_ms.saturating_sub(since)) >= timeout,
        None => {
            hold.idle_since_ms = Some(now_ms);
            false
        }
    }
}
