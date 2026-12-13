//! The repo anchor and the one call guard: the launch directory fixes the repository a session answers for,
//! and every tool call names a `projectPath` inside it (spec items 4, 6 and 8).

pub mod index_root_admission;
mod is_inside_anchor;
mod missing_project_path_text;
mod repo_anchor;
pub mod resolve_repo_anchor;
pub mod session_call_guard;
pub use index_root_admission::index_root_admission;
pub use is_inside_anchor::is_inside_anchor;
pub use missing_project_path_text::MISSING_PROJECT_PATH_TEXT;
pub use repo_anchor::RepoAnchor;
pub use resolve_repo_anchor::resolve_repo_anchor;
pub use session_call_guard::session_call_guard;
