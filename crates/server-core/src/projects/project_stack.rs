use std::path::{Path, PathBuf};
use std::sync::Arc;

pub type ProjectStack = Arc<dyn Fn(&Path, Option<&str>) -> Vec<PathBuf> + Send + Sync>;
