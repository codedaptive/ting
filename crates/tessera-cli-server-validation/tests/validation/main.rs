//! Validation (rule 11) measures performance or accuracy, or runs the
//! shipped binary, built in release (GROUP=validation). `store_perf` times store-backed resolution over copies of the
//! workspace's crates; its tests are ignored and run by hand. `install_check` runs the shipped binary's install check
//! with a wall-clock wait. `resolve` holds the resolve lane's validation tests, all ignored and run by hand.
//! `server` holds the server lane's tests that run the built binary or read the real process table (its three procargs2 tests run neither).
//! `sync` holds the sync lane's measurements of cold builds, syncs and watch-driven syncs, ignored and run by hand,
//! and tests too large for the sync integration target.
//! `tools` holds the tools lane's tests that run a real binary or process, or time a traversal.
//! `process_slot`, `hold_slot`, `repo` and `echo` are tests/cli's, included by path so this binary holds its own lock.

#[path = "../fixtures/process/mod.rs"]
mod process;
#[macro_use]
#[path = "../fixtures/cases.rs"]
mod cases;

#[path = "../cli/echo.rs"]
mod echo;
#[path = "../cli/hold_slot.rs"]
mod hold_slot;
mod install_check;
mod index_parallel_resolution;
mod parallel_resolution_support;
mod support;
#[path = "../cli/process_slot.rs"]
mod process_slot;
#[path = "../cli/repo.rs"]
mod repo;
mod resolve;
mod server;
mod store_perf;
mod sync;
mod tools;
