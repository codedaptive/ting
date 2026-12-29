use ::store::StoreError;
use std::path::Path;
use std::sync::Arc;

pub type StatusBuiltCheck = Arc<dyn Fn(&Path, Option<&str>) -> Result<bool, StoreError> + Send + Sync>;
