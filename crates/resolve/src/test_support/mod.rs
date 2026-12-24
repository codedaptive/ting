//! Resolution-driver fixtures for Pascal, Swift and Rust tests.

mod pascal_project;
mod rust_caller;
mod rust_caller_at;
#[cfg(test)]
mod rust_caller_at_tests;
mod rust_caller_named;
#[cfg(test)]
mod rust_caller_named_tests;
mod rust_caller_new;
#[cfg(test)]
mod rust_caller_new_tests;
mod rust_caller_node;
#[cfg(test)]
mod rust_caller_node_tests;
mod rust_project;
mod sample_rust_project;
mod swift_project;
mod with_project_files;
pub(crate) use pascal_project::pascal_project;
pub(crate) use rust_caller::RustCaller;
pub(crate) use rust_project::rust_project;
pub(crate) use sample_rust_project::sample_rust_project;
pub(crate) use swift_project::node_at;
pub(crate) use swift_project::swift_project;
pub(crate) use with_project_files::with_project_files;
