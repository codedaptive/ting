use std::path::Path;
use std::sync::OnceLock;

static STATE_DIR: OnceLock<String> = OnceLock::new();

pub fn set_writer_state_dir(dir: &Path) {
    STATE_DIR.get_or_init(|| dir.to_string_lossy().into_owned());
}

pub(crate) fn writer_state_dir() -> Option<String> {
    STATE_DIR.get().cloned()
}
