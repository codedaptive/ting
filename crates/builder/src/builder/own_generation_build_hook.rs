use std::sync::Arc;

pub(super) type OwnGenerationBuildHook = Arc<dyn Fn(u64) -> bool + Send + Sync>;
