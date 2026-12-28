mod clock;
mod deadline;
mod deadline_at;
mod deadline_since;
mod deadline_elapsed;
#[cfg(test)]
mod deadline_elapsed_tests;
mod deadline_wait_for;
mod resolve_status_deadline;
mod spawn_read;
mod status_deadline_env;
mod system_clock;

pub use clock::Clock;
pub use deadline::Deadline;
pub use resolve_status_deadline::resolve_status_deadline;
pub use spawn_read::spawn_read;
pub use status_deadline_env::STATUS_DEADLINE_ENV;
pub use system_clock::SystemClock;

#[cfg(test)]
mod deadline_tests;
#[cfg(test)]
mod deadline_at_tests;
#[cfg(test)]
mod deadline_wait_for_tests;
#[cfg(test)]
mod resolve_status_deadline_tests;
#[cfg(test)]
mod spawn_read_tests;
#[cfg(test)]
mod system_clock_tests;
