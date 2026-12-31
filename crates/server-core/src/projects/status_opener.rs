use super::{ProjectHandle, StatusOpenError};
use std::path::Path;
use std::sync::Arc;

pub type StatusOpener =
    Arc<dyn Fn(&Path, Option<&str>) -> Result<Arc<dyn ProjectHandle>, StatusOpenError> + Send + Sync>;
