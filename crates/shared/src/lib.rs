//! Graph records, file classification, paths and text shared across Ting.

mod program_name;
mod unattended_program_name;

pub use program_name::PROGRAM_NAME;
pub use sensitive_path::{
    sensitive_directory_refusal, sensitive_directory_refusal_with_home, unsafe_index_root_reason,
    validate_project_path, validate_project_path_with_home,
};
pub use shared_files::*;
pub use shared_git as git;
pub use shared_model::*;
pub use shared_paths::sensitive_path;
pub use shared_text::*;
pub use unattended_program_name::UNATTENDED_PROGRAM_NAME;

#[cfg(feature = "test-support")]
pub mod test_pids;
#[cfg(feature = "test-support")]
pub mod test_repo;
#[doc(hidden)]
pub mod test_support;
