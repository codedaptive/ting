use std::path::Path;

use super::release_every_hold::release_every_hold;
use super::service_shared::ServiceShared;
use super::state_guard::StateGuard;
use crate::folder::is_absent;
use crate::registry::{project_layer_of, registered_project_of, tear_down_root, unregister_project};
use ::shared::git::default_vcs;

pub(super) fn drop_gone_roots<'a>(shared: &'a ServiceShared, mut state: StateGuard<'a>) -> StateGuard<'a> {
    if state.gone_roots.is_empty() {
        return state;
    }
    let roots = std::mem::take(&mut state.gone_roots);
    drop(state);
    for root in roots.iter().filter(|root| is_absent(Path::new(root))) {
        drop_gone_root(shared, root);
    }
    shared.notify();
    shared.lock()
}

fn drop_gone_root(shared: &ServiceShared, root: &str) {
    let state_dir = &shared.options.state_dir;
    let release = |root: &str| -> Result<(), String> {
        release_every_hold(shared, root);
        Ok(())
    };
    let message = match registered_project_of(state_dir, Path::new(root)) {
        Some(rec) => tear_down_root(state_dir, &default_vcs(), &rec, &release).map(|removed| match removed {
            true => format!("{root} is gone: released its holds and removed its registration"),
            false => format!("{root} is gone: released its holds; its registration was kept"),
        }),
        None => release(root).and_then(|()| {
            let had_layer = project_layer_of(state_dir, Path::new(root)).is_some();
            unregister_project(state_dir, Path::new(root))
                .map(|_| match had_layer {
                    true => format!("{root} is gone: released its holds and removed its leftover layer record"),
                    false => format!("{root} is gone: released its holds; it had no registration"),
                })
                .map_err(|error| format!("could not drop the layer of {root}: {error}"))
        }),
    };
    shared.log(&message.unwrap_or_else(|error| error));
}
