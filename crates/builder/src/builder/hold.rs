use std::sync::Arc;

use super::hold_phase::HoldPhase;
use super::BuilderFreshness;
use crate::folder::LiveHandle;
use ::store::Store;
use ::watch_sync::WatchSync;
use ::search::search::corpus::SearchWriter;

pub(super) struct Hold {
    pub(super) generation: u64,
    pub(super) phase: HoldPhase,
    pub(super) store: Option<Arc<Store>>,
    pub(super) base_handles: Arc<[LiveHandle]>,
    pub(super) search: Option<SearchWriter>,
    pub(super) watch: Option<Arc<WatchSync>>,
    pub(super) owner: bool,
    pub(super) closed: bool,
    pub(super) waits_for: Option<String>,
    pub(super) caught_up: bool,
    pub(super) catch_up_owed: bool,
    pub(super) catch_up_over: Option<u64>,
    pub(super) catch_up_failed_over: Option<u64>,
    pub(super) last_pushed: Option<BuilderFreshness>,
}

impl Hold {
    pub(super) fn opening(generation: u64) -> Hold {
        Hold {
            generation,
            phase: HoldPhase::Opening,
            store: None,
            base_handles: Arc::default(),
            search: None,
            watch: None,
            owner: false,
            closed: false,
            waits_for: None,
            caught_up: false,
            catch_up_owed: false,
            catch_up_over: None,
            catch_up_failed_over: None,
            last_pushed: None,
        }
    }
}
