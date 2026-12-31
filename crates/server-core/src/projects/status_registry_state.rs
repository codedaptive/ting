use ::store::registry::RegistryState;
use std::sync::Arc;

pub type StatusRegistryState = Arc<dyn Fn() -> Option<RegistryState> + Send + Sync>;
