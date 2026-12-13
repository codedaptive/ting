//! Track the service’s open indexes, their watchers and the callers waiting on jobs.

mod building;
mod hold;
mod indexed;
mod logging;
mod opening;
mod options;
mod poll;
mod release;
mod service_shared;
mod service_state;
mod sync;
mod wait;
mod watch;
pub use building::{await_work_under_way, detach_progress_request, queued_job, UnderWayEnd};
pub use hold::{root_key, Hold, HoldKey, HoldPhase};
pub use indexed::hold_indexed;
pub use logging::{format_job_line, kind_name, JobEvent};
pub use opening::{hold_root, HoldResult};
pub use options::{BuilderServiceOptions, BuilderTimings, HousekeepingHook};
pub use poll::{freshness_of, poll_holds};
pub use release::{release_every_hold, release_hold, release_root};
pub use service_shared::ServiceShared;
pub use service_state::ServiceState;
pub use sync::{caught_up, SyncHold};
pub use wait::{await_job, await_job_until, JobOutcome, DEADLINE_PASSED};
pub use watch::{start_hold_watch, stop_watch};
