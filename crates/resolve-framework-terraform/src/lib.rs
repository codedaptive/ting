//! Framework terraform for reference resolution.

mod join_relative;
mod nearest_ancestor_match;
mod parent_of;
mod read_node_span_match;
mod resolve_remote_output;
mod resolve_scoped_module_ref;
mod resolve_terraform;
mod terraform_framework;

pub use terraform_framework::TerraformFramework;
