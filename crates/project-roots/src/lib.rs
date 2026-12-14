//! Repository admission and index selection for CLI and server calls.

mod call_data_folder;
mod index_root_admission;
mod is_inside_anchor;
mod missing_project_path_text;
mod resolve_repo_anchor;
mod session_call_guard;
mod nearest_index_root;
mod nearest_index_root_in;
mod select_index_root_for_call;
mod select_index_root_for_call_in;
mod server_data_folder;

pub use call_data_folder::call_data_folder;
pub use index_root_admission::index_root_admission;
pub use is_inside_anchor::is_inside_anchor;
pub use missing_project_path_text::MISSING_PROJECT_PATH_TEXT;
pub use resolve_repo_anchor::resolve_repo_anchor;
pub use session_call_guard::session_call_guard;
pub use nearest_index_root::nearest_index_root;
pub use nearest_index_root_in::nearest_index_root_in;
pub use select_index_root_for_call::select_index_root_for_call;
pub use select_index_root_for_call_in::select_index_root_for_call_in;
pub use server_data_folder::server_data_folder;
