//! Server-side registration and lifecycle guidance.

pub mod insert_bounded;
mod tool_registry;
mod tool_registry_definitions;
pub use tool_registry::ToolRegistry;
#[cfg(feature = "test-support")]
pub mod fake_tool;
