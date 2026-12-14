//! Record job progress.

mod state;
pub use state::{begin_index_job, completion, copied_in, finish_index_job_removing, mark_copied_in, own_completion};
mod completion;
pub use completion::{record_caught_up, record_finished_job, write_count};
