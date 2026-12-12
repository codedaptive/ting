use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use super::build_ask::BuildAsk;
use super::running_builder::RunningBuilder;
use ::builder::BuilderFreshness;
use ::index::IndexProgress;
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
    pub(super) pending: HashMap<u64, Answer>,
    pub(super) held: HashMap<(String, Option<String>), (String, Option<String>)>,
    pub(super) open_held: HashSet<(String, Option<String>)>,
    pub(super) building: Vec<((String, Option<String>), BuildAsk)>,
    pub(super) fresh: HashMap<(String, Option<String>), BuilderFreshness>,
    pub(super) progress: HashMap<u64, Vec<IndexProgress>>,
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
            pending: HashMap::new(),
            held: HashMap::new(),
            open_held: HashSet::new(),
            building: Vec::new(),
            fresh: HashMap::new(),
            progress: HashMap::new(),
        }
    }
}
