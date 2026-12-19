use super::ProjectHandle;
use std::path::Path;
use std::sync::Arc;

pub type StatusOpener =
    Arc<dyn Fn(&Path, Option<&str>) -> Result<Arc<dyn ProjectHandle>, String> + Send + Sync>;
