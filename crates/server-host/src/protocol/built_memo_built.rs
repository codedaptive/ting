use super::built_memo::BuiltMemo;
use crate::engine::Engine;
use ::shared::git::canonical_path;
use std::path::Path;

impl BuiltMemo {
    pub(super) fn built(&self, engine: &Engine, dir: &Path, folder: Option<&str>) -> bool {
        let built = self.own_layer_built(engine, dir, folder).unwrap_or_else(|| {
            *self
                .indexes
                .borrow_mut()
                .entry(canonical_path(dir))
                .or_insert_with(|| engine.projects.status_index_built_in(dir, folder).unwrap_or(true))
        });
        if let Some((_, report)) = self.start.borrow_mut().take_if(|(start, _)| *start == canonical_path(dir)) {
            let _ = report.send(built);
        }
        built
    }
}
