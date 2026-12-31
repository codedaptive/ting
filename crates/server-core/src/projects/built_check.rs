use std::path::Path;
use std::sync::Arc;

pub type BuiltCheck = Arc<dyn Fn(&Path, Option<&str>) -> bool + Send + Sync>;
