//! Search indexed files and group fresh hits by enclosing symbol.

pub mod fresh;
pub mod group;
pub mod lookup;
pub mod result;

pub use fresh::file_matches_row;
pub use group::grep_index;
