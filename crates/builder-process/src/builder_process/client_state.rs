use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use super::build_ask::BuildAsk;
use super::running_builder::RunningBuilder;
use super::BuildEvent;
use ::builder::BuilderFreshness;
use ::watch_sync::WatchSyncError;

pub(super) type Answer = Option<Result<Option<serde_json::Value>, WatchSyncError>>;

pub(super) struct ClientState {
    pub(super) child: Option<RunningBuilder>,
    pub(super) up: bool,
    pub(super) stopping: bool,
    pub(super) generation: u64,
    pub(super) backoff: Duration,
    pub(super) restart_at: Option<Instant>,
    pub(super) next_id: u64,
    pub(super) ceilings: HashMap<u64, super::OverCeiling>,
    pub(super) pending: HashMap<u64, Answer>,
    pub(super) resend_once: HashSet<u64>,
    pub(super) held: HashMap<(String, Option<String>), (String, Option<String>)>,
    pub(super) building: Vec<((String, Option<String>), BuildAsk)>,
    pub(super) fresh: HashMap<(String, Option<String>), BuilderFreshness>,
    pub(super) progress: HashMap<u64, Vec<BuildEvent>>,
}

impl ClientState {
    pub(super) fn new(restart_min: Duration) -> ClientState {
        ClientState {
            child: None,
            up: false,
            stopping: false,
            generation: 0,
            backoff: restart_min,
            restart_at: None,
            next_id: 1,
            ceilings: HashMap::new(),
            pending: HashMap::new(),
            resend_once: HashSet::new(),
            held: HashMap::new(),
            building: Vec::new(),
            fresh: HashMap::new(),
            progress: HashMap::new(),
        }
    }
}
