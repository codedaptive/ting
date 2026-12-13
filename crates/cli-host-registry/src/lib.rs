//! Read and change the project registry.

mod format_project_list;
mod print_seed_outcome;
mod project_common_dir;
mod run_project_list;
mod run_project_pin;
mod run_project_register;
mod run_project_remove;
mod run_project_seed;
mod run_project_unpin;

pub use run_project_list::run_project_list;
pub use run_project_pin::run_project_pin;
pub use run_project_register::run_project_register;
pub use run_project_remove::run_project_remove;
pub use run_project_seed::run_project_seed;
pub use run_project_unpin::run_project_unpin;
