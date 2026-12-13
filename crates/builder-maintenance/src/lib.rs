//! Queue maintenance behind index work and collect a result for each step.

mod gone;
mod step;
mod window;
pub use step::maintenance_job;
pub use window::run_maintenance;
