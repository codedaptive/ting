//! An index's state (server spec rules 52 and 56): its write count, the number of index jobs finished on it, and
//! its incomplete mark, set while a job runs. `Store::begin_index_job` sets the mark in a job's first write;
//! `Store::finish_index_job` lands the job's last rows, raises the count and clears the incomplete and copied-in marks in one write
//! (`Store::finish_index_job_removing` also deletes the metadata keys it is given);
//! `Store::write_count` and `Store::completion` (an `IndexCompletion`) read them back, and `Store::own_completion`
//! reads the store's own completion alone. The copied-in mark (rule 55) is set by `Store::mark_copied_in`, read by
//! `Store::copied_in` and cleared by a finished job or by `Store::record_caught_up`, a sync's write with no row changed.
//! On an overlay write handle `write_count` and `own_completion` answer for
//! the overlay's own file, never the base's, and `completion` folds every layer's.
//! `Store::read_one_state` runs a read wholly within one state of the index (rule 54): `read_settled` brackets it
//! between two readings of every layer's stamps (`LayerStamps`), and tries again, up to `STATE_READ_TRIES` times,
//! when a commit landed while it read. It answers a `StateRead`: the value with each layer's `LayerState`, or
//! `Unsettled` with no value.

mod begin_index_job;
mod completion;
mod copied_in;
mod finish_index_job;
mod finish_index_job_removing;
mod index_completion;
mod layer_stamps;
mod layer_state;
mod mark_copied_in;
mod own_completion;
mod read_one_state;
pub(in crate::database) mod read_settled;
mod record_caught_up;
pub(in crate::database) mod record_finished_job;
mod state_read;
mod state_read_tries;
mod write_count;
pub use index_completion::IndexCompletion;
pub use layer_state::LayerState;
pub use state_read::StateRead;
pub use state_read_tries::STATE_READ_TRIES;
#[cfg(test)]
mod read_settled_tests;
