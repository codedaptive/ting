use std::path::Path;

use ::store::{LayeredStore, OverlayBase, StateRead, Store};

pub fn layer_has_finished_job(path: &Path, base: Option<Box<dyn OverlayBase>>) -> bool {
    if !path.is_file() || Store::needs_rebuild(path) {
        return false;
    }
    let Some(base) = base else {
        return Store::open_reader(path).and_then(|store| store.write_count()).is_ok_and(|n| n >= 1);
    };
    match LayeredStore::open_reader(path, base).and_then(|layer| layer.read_one_state(|_| Ok(()))) {
        Ok(StateRead::Read { states, .. } | StateRead::Unsettled { states }) => {
            states.first().is_some_and(|own| own.writes >= 1)
        }
        Err(_) => false,
    }
}
