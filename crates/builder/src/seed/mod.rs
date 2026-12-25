mod clear_data_folder;
mod clear_rebuild_folder;
mod discard_abandoned_index;
mod discard_index_files;
mod discard_replaced_index;
mod foreign_store_names;
mod is_abandoned_index;
mod is_finished_index;
mod is_unfinished_index;
mod store_files_in;
mod take_root_lock;
mod kept_rebuild_store_names;
mod kept_rebuild_stores;
pub(crate) use kept_rebuild_stores::kept_rebuild_stores;
mod shown_ting_store;
mod write_target_gitignore;
pub(crate) use clear_rebuild_folder::clear_rebuild_folder;
pub use discard_abandoned_index::discard_abandoned_index;
pub(crate) use discard_index_files::discard_index_files;
pub(crate) use discard_replaced_index::discard_replaced_index;
pub(crate) use store_files_in::store_files_in;
pub(crate) use shown_ting_store::shown_ting_store;
pub(crate) use write_target_gitignore::write_target_gitignore;
pub use is_abandoned_index::is_abandoned_index;
pub use is_finished_index::is_finished_index;
pub use is_unfinished_index::is_unfinished_index;

#[cfg(test)]
mod is_finished_index_tests;
#[cfg(test)]
mod write_target_gitignore_tests;
#[cfg(test)]
mod is_unfinished_index_tests;
#[cfg(test)]
mod is_abandoned_index_tests;
#[cfg(test)]
mod discard_abandoned_index_tests;
#[cfg(test)]
mod discard_index_files_tests;
#[cfg(test)]
mod clear_rebuild_folder_tests;
#[cfg(test)]
mod clear_data_folder_tests;
#[cfg(test)]
mod foreign_store_names_tests;
#[cfg(test)]
mod discard_replaced_index_tests;
#[cfg(test)]
pub(crate) mod live_holder;
