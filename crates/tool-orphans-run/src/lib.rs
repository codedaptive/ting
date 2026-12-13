//! Check the requested diff and index currency before producing a report.

mod base_required;
mod orphans_answer;
mod orphans_completeness;
mod run_orphans;

pub use base_required::base_required;
pub use orphans_answer::OrphansAnswer;
pub use run_orphans::run_orphans;

mod orphans_args;
pub use orphans_args::OrphansArgs;
