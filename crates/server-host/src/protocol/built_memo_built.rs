use super::built_memo::BuiltMemo;
use crate::engine::Engine;
use ::shared::git::canonical_path;
use std::path::Path;

impl BuiltMemo {
    pub(super) fn built(&self, engine: &Engine, dir: &Path, folder: Option<&str>) -> bool {
        self.own_layer_built(engine, dir, folder).unwrap_or_else(|| {
            *self
                .indexes
                .borrow_mut()
                .entry(canonical_path(dir))
                .or_insert_with(|| engine.projects.index_built_in(dir, folder))
        })
    }
}
