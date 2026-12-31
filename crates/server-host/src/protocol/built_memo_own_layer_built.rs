use super::built_memo::BuiltMemo;
use crate::engine::Engine;
use ::shared::git::canonical_path;
use std::path::Path;

impl BuiltMemo {
    pub(super) fn own_layer_built(&self, engine: &Engine, dir: &Path, folder: Option<&str>) -> Option<bool> {
        let probe = *self
            .own_layers
            .borrow_mut()
            .entry(canonical_path(dir))
            .or_insert_with(|| engine.own_layer_built_for_status(dir, folder).transpose());
        self.layer_busy.set(probe.is_err());
        probe.ok().flatten()
    }
}
