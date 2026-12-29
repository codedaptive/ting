use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use super::hold_phase::HoldPhase;
use super::{BuilderFreshness, WatchKind};
use ::watcher::LineageWatch;
use ::store::Store;
use ::watch_sync::WatchSync;
use ::search::search::corpus::SearchWriter;

pub(super) struct Hold {
    pub(super) generation: u64,
    pub(super) phase: HoldPhase,
    pub(super) store: Option<Arc<Store>>,
    pub(super) search: Option<SearchWriter>,
    pub(super) watch: Option<Arc<WatchSync>>,
    pub(super) lineage: Option<LineageWatch>,
    pub(super) watch_stale: bool,
    pub(super) head_moved: Arc<AtomicBool>,
    pub(super) last_head: Option<String>,
    pub(super) watch_kind: Option<WatchKind>,
    pub(super) owner: bool,
    pub(super) closed: bool,
    pub(super) caught_up: bool,
    pub(super) catch_up_owed: bool,
    pub(super) last_pushed: Option<BuilderFreshness>,
    pub(super) waiters: usize,
}

impl Hold {
    pub(super) fn opening(generation: u64) -> Hold {
        Hold {
            generation,
            phase: HoldPhase::Opening,
            store: None,
            search: None,
            watch: None,
            lineage: None,
            watch_stale: false,
            head_moved: Arc::new(AtomicBool::new(true)),
            last_head: None,
            watch_kind: None,
            owner: false,
            closed: false,
            caught_up: false,
            catch_up_owed: false,
            last_pushed: None,
            waiters: 0,
        }
    }
}
