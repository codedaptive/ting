use std::path::Path;
use std::sync::Arc;

pub type ProjectStamp = Arc<dyn Fn(&Path, Option<&str>) -> String + Send + Sync>;
