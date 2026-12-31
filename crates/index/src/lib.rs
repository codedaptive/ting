//! Index building and incremental synchronization.
//!
//! - `hooks`: git hooks that refresh the index when the live watcher is off.
//! - `index`: cold builds with discovery, extraction, writes and resolution.
//! - `search`: calls to the search sidecar through the `SearchSink` seam.
//! - `project_index`: shared store/search build, discard and sync operations; callers own lock policy.
//! - `git_state`: the indexed commit and uncommitted paths.
//! - `resolve_pool`: how many resolver workers a run gets.
//! - `engine`: incremental synchronization of an index with its tree.
//! - `overlay`: the changes an overlay must re-read or drop relative to its base revision, the overlay build over
//!   them, and the fold-in of a landed revision into the base.
//! - `status_facts`: what status reports about the index (run state, build stamps, re-index advice, health).

pub mod engine;
pub mod overlay;
mod git_state;
mod hooks;
mod index;
mod resolve_pool;
pub mod project_index;
mod search;
mod status_facts;
pub use engine::*;
pub use git_state::*;
pub use hooks::*;
pub use index::*;
pub use project_index::*;
pub use resolve_pool::*;
pub use search::*;
pub use status_facts::*;
pub use ::extract_base::EXTRACTION_VERSION;
pub use ::source_files::MAX_SOURCE_FILE_SIZE_BYTES;
