//! Record job progress and retry reads that cross a commit.

mod state;
pub use state::{begin_index_job, completion, copied_in, finish_index_job_removing, mark_copied_in, own_completion};
mod completion;
pub use completion::{read_settled, record_caught_up, record_finished_job, write_count};
