//! A creation-owned group leader. An unreaped leader retains its PID, preventing its reuse as a new group ID;
//! opted-in leaders may be reaped by a waiter after exit, so teardown must then prove absence without signalling it.
use std::process::{Child, ExitStatus};

pub struct GuardProcess {
    pub child: Child,
    pub expected: u32,
    pub token: u64,
    pub reap_on_exit: bool,
    pub status: Option<ExitStatus>,
}
