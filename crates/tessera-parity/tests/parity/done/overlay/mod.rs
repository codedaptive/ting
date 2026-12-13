//! Done 6, the overlay index: judges the evidence `bin/done-6.sh` gathered.
mod judge_answers;
mod judge_base_untouched;
mod judge_fold;
mod judge_no_copy;
mod judge_overlay_bound;
mod normalise_answer;
mod read_file_stamps;
mod read_meta;
mod read_state_listing;
mod restamped_paths;
pub(crate) mod run_done_6;
mod state_file;
mod strip_index_state;

pub use judge_answers::judge_answers;
pub use judge_base_untouched::judge_base_untouched;
pub use judge_fold::judge_fold;
pub use judge_no_copy::judge_no_copy;
pub use judge_overlay_bound::judge_overlay_bound;
pub use normalise_answer::normalise_answer;
pub use read_file_stamps::read_file_stamps;
pub use read_meta::read_meta;
pub use read_state_listing::read_state_listing;
pub use restamped_paths::restamped_paths;
pub use state_file::StateFile;
pub use strip_index_state::strip_index_state;
