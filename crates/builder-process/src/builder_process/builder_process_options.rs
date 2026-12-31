use std::sync::Arc;
use std::time::Duration;

use ::builder::BuilderServiceOptions;

#[derive(Clone)]
pub struct BuilderProcessOptions {
    pub service: BuilderServiceOptions,
    pub exit_grace: Duration,
    pub idle_exit: Duration,
    pub stop_signal: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    pub queue_busy_wait: Duration,
    pub queue_retry: Duration,
}
