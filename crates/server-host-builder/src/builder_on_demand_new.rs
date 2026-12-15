//! `BuilderOnDemand::new`.

use super::builder_slot::BuilderSlot;
use super::BuilderOnDemand;
use ::builder_process_client::BuilderClientOptions;
use std::path::Path;
use std::sync::Mutex;

impl BuilderOnDemand {
    /// The builder `<program> builder` for the machine state dir `state_dir`, on sync's settings
    /// (`BuilderClientOptions::new`: its timings, its diagnostics on stderr), not started yet. The builder is
    /// given `CCTING_STATE_DIR=<state_dir>`, so it claims the state dir this server resolved even where it
    /// came from `HOME` rather than that variable.
    pub fn new(program: &Path, state_dir: &Path) -> BuilderOnDemand {
        let mut options = BuilderClientOptions::new(program);
        options
            .envs
            .push(("CCTING_STATE_DIR".into(), state_dir.into()));
        BuilderOnDemand {
            options,
            slot: Mutex::new(BuilderSlot::Idle),
        }
    }
}
