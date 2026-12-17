//! Program names and temporary projects for tests.

mod program_name;
mod unattended_program_name;

pub use program_name::PROGRAM_NAME;
pub use unattended_program_name::UNATTENDED_PROGRAM_NAME;

#[cfg(feature = "test-support")]
pub mod test_pids;
#[cfg(feature = "test-support")]
pub mod test_repo;
#[doc(hidden)]
pub mod test_support;
