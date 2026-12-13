//! `StoreContext`: the `ResolutionContext` over the index database (`::store`) and the project root on disk,
//! with bounded per-run memos of its answers (`MemoBounds`) and the counts of its own work (`ContextProfile`,
//! `ReadCounts`).

mod context_memo;
mod context_profile;
mod is_known_path;
mod list_subdirectories;
mod memo_bounds;
mod store_context;
mod store_context_cobol_module;
mod store_context_files_by_stem;
mod store_context_forget_supertypes;
mod store_context_known_file;
mod store_context_memoized;
mod store_context_profile;
mod store_context_resolution;
mod store_context_take_error;
pub use context_profile::ContextProfile;
pub use memo_bounds::MemoBounds;
pub use context_profile::ReadCounts;
pub use store_context::StoreContext;

mod disk_reads;

mod supertypes;
