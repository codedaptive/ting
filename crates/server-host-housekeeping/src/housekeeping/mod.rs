//! The machine server's housekeeping (fork 4fdda779 housekeeping.ts:1-112, teardown.ts): every
//! CCTING_HOUSEKEEPING_INTERVAL_MS (default 60 s, 0 off) one pass releases each project the server holds whose
//! directory or index file is gone, then runs the server's after-pass step (the idle release and a pinned-opener
//! pass, wired in `Daemon::start`). The server is read-only, so it never runs the fork's registry sweep, which
//! deletes the indexes of removed worktrees: that is the index builder's.
//!
//! The roots a pass looks at are the open-project table's alone. The fork also tracks the roots its query-pool
//! workers may still hold (housekeeping.ts:29-37, :92-111); Ting has no query pool, so it has no counterpart.

mod housekeeping_interval;
mod housekeeping_interval_env;
mod housekeeping_timer;
mod housekeeping_timer_start;
mod housekeeping_timer_stop;
mod run_housekeeping_pass;
pub use housekeeping_interval::housekeeping_interval;
pub use housekeeping_interval_env::HOUSEKEEPING_INTERVAL_ENV;
pub use housekeeping_timer::HousekeepingTimer;
pub use run_housekeeping_pass::run_housekeeping_pass;
