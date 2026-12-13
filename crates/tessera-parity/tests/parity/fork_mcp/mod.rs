//! Fork MCP mapping, golden capture, and sandbox support.
mod fixture;
mod install_mcp_fakes;

pub(crate) use install_mcp_fakes::install_mcp_fakes;
mod mapping_tests;
mod skipped_tests;
mod harness_tests;
mod features;
