//! `BuilderOnDemand`: the index builder of a server process, started by the first call that needs it.

use super::builder_slot::BuilderSlot;
use ::builder_process_client::BuilderClientOptions;
use std::sync::Mutex;

/// The `ProjectBuilder` of a server process: sync's `BuilderClient` (which runs `<program> builder` as a child and
/// restarts it), started by the first `ensure`, `sync`, `seed`, `catch_up_layer` or maintenance request. A server candidate that exits before
/// any request starts no builder. `release` before that start does nothing; `stop` stops a started client,
/// and after it nothing starts one.
pub struct BuilderOnDemand {
    pub(super) options: BuilderClientOptions,
    pub(super) slot: Mutex<BuilderSlot>,
}
