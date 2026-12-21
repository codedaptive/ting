use std::path::Path;

use super::release_every_hold::release_every_hold;
use super::service_shared::ServiceShared;
use super::state_guard::StateGuard;
use crate::registry::{tear_down_gone_root, GoneTeardown};

pub(super) fn drop_gone_roots<'a>(shared: &'a ServiceShared, mut state: StateGuard<'a>) -> StateGuard<'a> {
    if state.gone_roots.is_empty() {
        return state;
    }
    let roots = std::mem::take(&mut state.gone_roots);
    drop(state);
    for root in &roots {
        drop_gone_root(shared, root);
    }
    shared.notify();
    shared.lock()
}

fn drop_gone_root(shared: &ServiceShared, root: &str) {
    let release = |r: &str| -> Result<(), String> {
        release_every_hold(shared, r);
        Ok(())
    };
    let message = match tear_down_gone_root(&shared.options.state_dir, Path::new(root), &release) {
        Ok(GoneTeardown::Present) => format!("{root} is back; nothing was torn down"),
        Ok(GoneTeardown::Removed) => format!("{root} is gone: removed its registration and layer"),
        Ok(GoneTeardown::Kept(o)) => format!("{root} is gone: its registration was kept ({o:?})"),
        Ok(GoneTeardown::LayerRemoved) => format!("{root} is gone: removed its leftover layer record"),
        Ok(GoneTeardown::LayerKept) => format!("{root} is back or re-registered; its layer was kept"),
        Ok(GoneTeardown::NothingRegistered) => format!("{root} is gone: released its holds; nothing was registered"),
        Err(m) => m,
    };
    shared.log(&message);
}
