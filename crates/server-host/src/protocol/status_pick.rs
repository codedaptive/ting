use super::cli_root::CliRoot;
use super::session_cli_command::BuilderReads;
use ::store::registry::RegistryState;
use std::sync::Arc;

pub(super) struct StatusPick {
    pub(super) root: CliRoot,
    pub(super) reads: BuilderReads,
    pub(super) built: Option<bool>,
    pub(super) registry: Option<Arc<RegistryState>>,
}
