//! The machine server's opener of pinned projects: a pinned database stays open and current (fork 4fdda779
//! pinned-open.ts:1-174).
//!
//! `<program> project pin` only writes the project registry (`builder::registry`, flag `PROJECT_FLAG_PINNED`);
//! nothing tells the server. The idle release honours the pin (a pinned project is never idle-released, through
//! `root_is_pinned`), but a project nobody has called yet is not open in the server, so after a restart a pinned
//! standing worktree would be neither open nor watched until its first tool call. The opener closes that gap by
//! reading the registry: once at the machine server's start (`Daemon::start`, with a builder), and again after every housekeeping
//! pass, so a pin made while the server runs needs no control request: it is picked up by the first pass that
//! starts after the pass in flight, if any, has finished, which is at a housekeeping tick after that. A pass has no
//! time bound (each open waits on the builder), and a call to `pass` while one runs waits for that pass instead of
//! starting another. With CCTING_HOUSEKEEPING_INTERVAL_MS=0 no pass runs after the first, so a later pin is
//! picked up at the next server start only.
//!
//! What "open" means is the engine's own path for a tool call that names the root, with no session: the builder is
//! asked to hold the root (its watcher, its writer slot, a catch-up sync), then the server opens it read-only. The
//! server writes nothing here, and a root with no index is never given one: the opener skips it rather than
//! cold-building it, because a pin is a request to keep an existing project current, not to index a directory.
//!
//! Unpinning needs nothing from the opener: the project stays open with the time it was opened, and the idle
//! release closes it once it has been idle past CCTING_PROJECT_IDLE_TIMEOUT_MS (re-run after each housekeeping
//! pass, because no call arms it).

mod flight;
mod pinned_open_failure;
mod pinned_opener;
mod pinned_opener_deps;
mod pinned_opener_new;
mod pinned_opener_note;
mod pinned_opener_pass;
mod pinned_opener_run;
mod pinned_opener_stop;
#[cfg(test)]
mod pinned_opener_waiting;
mod pinned_roots_from_registry;
mod reason_of;
mod root_is_pinned;
mod unopenable_reason;
pub use pinned_open_failure::PinnedOpenFailure;
pub use pinned_opener::PinnedOpener;
pub use pinned_opener_deps::PinnedOpenerDeps;
pub use pinned_roots_from_registry::pinned_roots_from_registry;
pub use root_is_pinned::root_is_pinned;
#[cfg(test)]
mod flight_tests;
#[cfg(test)]
mod pinned_opener_deps_tests;
#[cfg(test)]
mod pinned_opener_new_tests;
#[cfg(test)]
mod pinned_opener_note_tests;
#[cfg(test)]
mod pinned_opener_pass_tests;
#[cfg(test)]
mod pinned_opener_run_tests;
#[cfg(test)]
mod pinned_opener_stop_tests;
#[cfg(test)]
mod pinned_opener_tests;
#[cfg(test)]
mod pinned_opener_waiting_tests;
#[cfg(test)]
mod pinned_roots_from_registry_tests;
#[cfg(test)]
mod reason_of_tests;
#[cfg(test)]
mod root_is_pinned_tests;
#[cfg(test)]
mod unopenable_reason_tests;
