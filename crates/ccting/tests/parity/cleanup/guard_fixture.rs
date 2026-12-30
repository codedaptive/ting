//! Pending creation handles and immutable completed exit/group proof live with the root until its disposal.
use std::collections::BTreeMap;
use std::process::Child;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::{GuardEvent, GuardProbeProof, GuardProcess, GuardSignal};

#[derive(Default)]
pub struct GuardFixture {
    pub processes: Vec<GuardProcess>,
    pub completed: Vec<GuardProbeProof>,
    pub commands: Vec<Child>,
    // None marks an inspection's off-lock owner; Some returns its Child to teardown, never sharing a handle.
    pub inspections: BTreeMap<u64, Option<Child>>,
    pub in_teardown: bool,
    pub unowned: Vec<u32>,
    pub signal: GuardSignal,
    pub probe_errno: Option<Option<i32>>,
    // Test-only kernel-exit observation override, consumed by the next Kill teardown; None uses the 60 s hang guard.
    pub hang_guard: Option<Duration>,
    pub events: Vec<GuardEvent>,
    pub audit: Option<Arc<Mutex<Vec<GuardEvent>>>>,
    // Test-only seam: teardown takes and runs it once it holds this fixture, before it observes. None does nothing.
    pub before_observe: Option<Box<dyn FnOnce() + Send>>,
}
