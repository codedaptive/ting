//! Check whether a root still qualifies for an automatic cold build.

mod admit;
pub use admit::{admit_cold_build, ColdBuildRefusal};
