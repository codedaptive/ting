use super::builder_slot::BuilderSlot;
use ::builder_process::BuilderClientOptions;
use std::sync::Mutex;

pub struct BuilderOnDemand {
    pub(super) options: BuilderClientOptions,
    pub(super) slot: Mutex<BuilderSlot>,
}
