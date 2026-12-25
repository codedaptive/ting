use std::sync::Arc;

pub(super) type GraphBeforeSealHook = Arc<dyn Fn(i64, i64, &str) + Send + Sync>;
