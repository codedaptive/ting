//! grep: the fork's grep-by-symbol (`src/extensions/queries/grep/`).

pub mod format;
pub mod fresh;
pub mod group;
pub mod lookup;
pub mod result;
pub use group::grep_index;
