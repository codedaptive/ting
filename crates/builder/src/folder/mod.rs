//! A request's index folder (SPEC rule 39): the folder name a request names, the default one this process's
//! `CCTING_DIR` gives when it names none, the folder part of a hold's key (`folder_key`, public: the client keys by
//! it too), and the writer locks of a root in that folder (`read_writer_lock_in` public: the client's layer check
//! reads it). A named folder's locks sit in that folder; the default folder's are host_lock's root forms.

mod folder_key;
mod index_folder;
mod is_absent;
mod is_rebuild_in_progress_in;
mod live_handle;
mod lock_path_in;
mod mark_writer_ready_in;
mod named_folder;
mod read_writer_lock_in;
mod release_writer_lock_in;
mod remove_ting_entries_in;
mod ting_removal;
mod try_acquire_writer_lock_in;
pub use folder_key::folder_key;
pub(crate) use index_folder::index_folder;
pub use is_absent::is_absent;
pub(crate) use is_rebuild_in_progress_in::is_rebuild_in_progress_in;
pub(crate) use live_handle::{live_holders, LiveHandle};
pub(crate) use lock_path_in::lock_path_in;
pub(crate) use mark_writer_ready_in::mark_writer_ready_in;
pub(crate) use named_folder::named_folder;
pub use read_writer_lock_in::read_writer_lock_in;
pub(crate) use release_writer_lock_in::release_writer_lock_in;
pub(crate) use remove_ting_entries_in::remove_ting_entries_in;
pub(crate) use ting_removal::TingRemoval;
pub(crate) use try_acquire_writer_lock_in::try_acquire_writer_lock_in;

#[cfg(test)]
mod folder_key_tests;
#[cfg(test)]
mod index_folder_tests;
#[cfg(test)]
mod is_absent_tests;
#[cfg(test)]
mod is_rebuild_in_progress_in_tests;
#[cfg(test)]
mod live_handle_tests;
#[cfg(test)]
mod lock_path_in_tests;
#[cfg(test)]
mod mark_writer_ready_in_tests;
#[cfg(test)]
mod named_folder_tests;
#[cfg(test)]
mod read_writer_lock_in_tests;
#[cfg(test)]
mod release_writer_lock_in_tests;
#[cfg(test)]
mod remove_ting_entries_in_tests;
#[cfg(test)]
mod try_acquire_writer_lock_in_tests;
