//! One shared engine serves independently scoped MCP and command sessions.

pub mod engine;
pub mod protocol;

pub mod builder;
use server_host_maintenance::maintenance;
