mod built_check;
mod database_open_error;
#[cfg(test)]
mod database_open_error_tests;
mod fake_project;
mod index_reader_opener;
mod fake_project_handle;
pub mod open_fake_project;
mod open_project;
mod open_project_is_idle_and_unused;
mod open_projects;
mod open_projects_ask_pin_check;
mod open_projects_close_all;
mod open_projects_close_idle;
mod open_projects_folder_key;
mod open_projects_held_folders;
mod open_projects_idle_timeout;
mod open_projects_index_built_in;
#[cfg(test)]
mod open_projects_index_built_in_tests;
mod open_projects_select_built_root;
mod status_built_check;
pub use status_built_check::StatusBuiltCheck;
mod open_projects_status_index_built_in;
#[cfg(test)]
mod open_projects_status_index_built_in_tests;
mod open_projects_with_status_built_check;
mod open_projects_new;
mod open_projects_next_due;
mod open_projects_open;
mod open_projects_open_in;
mod open_projects_open_status_in;
#[cfg(test)]
mod open_projects_open_status_in_tests;
#[cfg(test)]
mod open_projects_open_status_in_zit_tests;
mod open_projects_open_status_with;
#[cfg(test)]
mod open_projects_open_status_with_tests;
mod open_projects_opened_status_since;
#[cfg(test)]
mod open_projects_opened_status_since_tests;
mod open_projects_open_index_reader_in;
#[cfg(test)]
mod open_projects_open_index_reader_in_tests;
mod open_projects_is_fenced_in;
#[cfg(test)]
mod open_projects_is_fenced_in_tests;
mod open_projects_release;
mod open_projects_release_fenced_in;
mod open_projects_release_in;
mod open_projects_roots;
mod open_projects_set_pin_check;
mod open_projects_stamp_of;
mod open_projects_take_or_open;
mod open_projects_tell_released;
mod open_projects_with_built_check;
mod open_projects_with_index_reader;
mod open_projects_with_open_hook;
mod open_projects_with_opener_in;
mod open_projects_with_project_stamp;
mod open_projects_with_release_hook_in;
pub mod project_as_any;
mod project_handle;
mod project_idle_env;
pub mod project_idle_timeout;
mod project_opener;
mod project_opener_in;
mod open_projects_retire_status;
mod open_projects_status_read_bound;
#[cfg(test)]
mod open_projects_status_read_bound_tests;
mod open_projects_status_registry_state;
#[cfg(test)]
mod open_projects_status_registry_state_tests;
mod open_projects_with_status_registry;
mod open_projects_with_status_opener;
mod open_projects_with_status_read_bound;
mod open_status_project;
mod project_stamp;
mod project_id;
mod project_table;
mod status_project_handle;
mod status_open_is_idle_and_unused;
mod status_lineage_row;
mod status_lineage_row_graph;
mod status_lineage_read;
mod status_registry_state;
mod status_open_error;
mod status_open_error_from_string;
#[cfg(test)]
mod status_open_error_from_string_tests;
mod status_open_error_of_store;
#[cfg(test)]
mod status_open_error_of_store_tests;
mod status_opener;
mod status_project;
mod status_project_over;
pub use open_status_project::open_status_project;
pub use status_lineage_row::StatusLineageRow;
pub use status_lineage_row_graph::StatusLineageRowGraph;
pub use status_lineage_read::StatusLineageRead;
pub use status_registry_state::StatusRegistryState;
pub use status_open_error::StatusOpenError;
pub use status_opener::StatusOpener;
pub use status_project::StatusProject;
pub use status_project_over::status_project_over;
mod status_open;
pub mod spawn_idle_closer;
pub use built_check::BuiltCheck;
pub use database_open_error::database_open_error;
pub use fake_project::FakeProject;
pub use index_reader_opener::IndexReaderOpener;
pub use open_fake_project::open_fake_project;
pub use open_projects::OpenProjects;
pub use open_projects_folder_key::folder_key;
pub use project_as_any::project_as_any;
pub use project_handle::ProjectHandle;
pub use project_idle_env::PROJECT_IDLE_ENV;
pub use project_idle_timeout::project_idle_timeout;
pub use project_opener::ProjectOpener;
pub use project_opener_in::ProjectOpenerIn;
pub use project_stamp::ProjectStamp;
pub use spawn_idle_closer::spawn_idle_closer;
use open_project::OpenProject;
use project_table::ProjectTable;
#[cfg(test)]
mod test_opener;
#[cfg(test)]
mod fake_project_handle_tests;
#[cfg(test)]
mod fake_project_tests;
#[cfg(test)]
mod open_fake_project_tests;
#[cfg(test)]
mod open_project_tests;
#[cfg(test)]
mod open_project_is_idle_and_unused_tests;
#[cfg(test)]
mod open_projects_ask_pin_check_tests;
#[cfg(test)]
mod open_projects_close_all_tests;
#[cfg(test)]
mod open_projects_close_idle_tests;
#[cfg(test)]
mod open_projects_folder_key_tests;
#[cfg(test)]
mod open_projects_held_folders_tests;
#[cfg(test)]
mod open_projects_idle_timeout_tests;
#[cfg(test)]
mod open_projects_new_tests;
#[cfg(test)]
mod open_projects_next_due_tests;
#[cfg(test)]
mod open_projects_open_tests;
#[cfg(test)]
mod open_projects_open_in_tests;
#[cfg(test)]
mod open_projects_release_tests;
#[cfg(test)]
mod open_projects_release_fenced_in_tests;
#[cfg(test)]
mod open_projects_release_in_tests;
#[cfg(test)]
mod open_projects_release_in_zit_tests;
#[cfg(test)]
mod open_projects_set_pin_check_tests;
#[cfg(test)]
mod open_projects_roots_tests;
#[cfg(test)]
mod open_projects_tell_released_tests;
#[cfg(test)]
mod open_projects_tests;
#[cfg(test)]
mod open_projects_with_open_hook_tests;
#[cfg(test)]
mod open_projects_with_release_hook_in_tests;
#[cfg(test)]
mod project_as_any_tests;
#[cfg(test)]
mod project_handle_tests;
#[cfg(test)]
mod project_idle_env_tests;
#[cfg(test)]
mod project_idle_timeout_tests;
#[cfg(test)]
mod project_opener_tests;
#[cfg(test)]
mod project_opener_in_tests;
#[cfg(test)]
mod project_table_tests;
#[cfg(test)]
mod spawn_idle_closer_tests;
#[cfg(test)]
mod open_projects_select_built_root_tests;
