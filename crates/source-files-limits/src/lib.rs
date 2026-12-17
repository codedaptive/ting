//! Read regular files with a size bound and report their metadata.

mod open_source;
mod read_bounded_source;
mod read_bounded_with;
mod stat_of;
pub use read_bounded_source::read_bounded_source;
pub use stat_of::{stat, stat_of};

#[cfg(feature = "test-support")]
pub use open_source::open_source;
#[cfg(feature = "test-support")]
pub use read_bounded_with::read_bounded_with;
