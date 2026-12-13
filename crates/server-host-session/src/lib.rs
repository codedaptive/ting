//! One shared engine serves independently scoped MCP and command sessions.

pub mod engine;
pub mod protocol;

use server_host_builder::builder;
use server_host_maintenance::maintenance;
