use std::path::Path;
use std::sync::Arc;

pub type IndexReaderOpener = Arc<dyn Fn(&Path, Option<&str>) -> Result<Box<dyn ::store::OverlayBase>, String> + Send + Sync>;
