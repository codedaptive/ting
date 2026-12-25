//! The repo anchor and the one call guard: the launch directory fixes the repository a session answers for,
//! and every tool call names a `projectPath` inside it (spec items 4, 6 and 8).

pub mod nearest_index_root;
pub use nearest_index_root::nearest_index_root;
pub mod nearest_index_root_in;
pub use nearest_index_root_in::nearest_index_root_in;
pub mod index_root_admission;
pub mod select_index_root_for_call;
pub mod select_index_root_for_call_in;
mod select_index_root_with_git;
mod index_built_in;
mod is_inside_anchor;
mod missing_project_path_text;
mod nearest_built_root;
mod own_layer_built_in;
mod repo_anchor;
pub mod resolve_repo_anchor;
mod same_data_folder;
pub mod server_data_folder;
pub use server_data_folder::server_data_folder;
pub mod session_call_guard;
pub use index_root_admission::index_root_admission;
pub use select_index_root_for_call::select_index_root_for_call;
pub use select_index_root_for_call_in::select_index_root_for_call_in;
pub use index_built_in::index_built_in;
pub use is_inside_anchor::is_inside_anchor;
pub use missing_project_path_text::MISSING_PROJECT_PATH_TEXT;
pub use nearest_built_root::nearest_built_root;
pub use own_layer_built_in::own_layer_built_in;
pub use repo_anchor::RepoAnchor;
pub use resolve_repo_anchor::resolve_repo_anchor;
pub use same_data_folder::same_data_folder;
pub use session_call_guard::session_call_guard;
#[cfg(test)]
mod index_root_admission_tests;
#[cfg(test)]
mod index_built_in_tests;
#[cfg(test)]
mod is_inside_anchor_tests;
#[cfg(test)]
mod missing_project_path_text_tests;
#[cfg(test)]
mod nearest_built_root_tests;
#[cfg(test)]
mod own_layer_built_in_tests;
#[cfg(test)]
mod repo_anchor_tests;
#[cfg(test)]
mod resolve_repo_anchor_tests;
#[cfg(test)]
mod same_data_folder_tests;
#[cfg(test)]
mod session_call_guard_tests;
#[cfg(test)]
mod select_index_root_for_call_tests;
#[cfg(test)]
mod select_index_root_for_call_in_tests;
#[cfg(test)]
mod select_index_root_with_git_tests;
