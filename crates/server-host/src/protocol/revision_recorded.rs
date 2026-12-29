use crate::engine::Engine;
use ::repo_state::Vcs;
use std::path::Path;
use std::sync::Arc;

pub(super) fn revision_recorded(
    engine: &Arc<Engine>,
    root: &Path,
    folder: Option<&str>,
) -> Box<dyn FnOnce() -> bool + Send> {
    let engine = Arc::clone(engine);
    let root = root.to_owned();
    let folder = folder.map(str::to_owned);
    Box::new(move || {
        ::shared::git::default_vcs().revision(&root).is_ok_and(|revision| !revision.0.is_empty())
            || engine.index_has_revision(&root, folder.as_deref())
    })
}
